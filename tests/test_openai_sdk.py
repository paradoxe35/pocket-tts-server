"""End-to-end tests through OpenAI's official Python SDK, against a running server.

    tests/run.sh            # starts servers (with and without a key) and runs this file

Environment: BASE_URL (the server), API_KEY (set when the server requires it), CLONE_MODEL
(a model that can clone voices, e.g. africa-swh, or empty to skip cloning).
"""

import base64
import concurrent.futures
import io
import json
import math
import os
import struct
import time
import urllib.request
import wave

import openai
import pytest

BASE_URL = os.environ.get("BASE_URL", "http://localhost:8000")
API_KEY = os.environ.get("API_KEY", "")
CLONE_MODEL = os.environ.get("CLONE_MODEL", "")
TEXT = "Hello there. This is a short test of the speech server."


def client(key=None):
    return openai.OpenAI(base_url=f"{BASE_URL}/v1", api_key=key if key is not None else (API_KEY or "unused"), max_retries=0)


def health():
    return json.load(urllib.request.urlopen(f"{BASE_URL}/health", timeout=10))


def pcm_seconds(data):
    return len(data) / 2 / 24000


def test_health_is_open_and_reports_auth():
    h = health()
    assert h["status"] == "ok"
    assert h["auth_required"] == bool(API_KEY)


def test_models_list_has_languages_but_not_openai_names():
    models = client().models.list().data
    ids = {m.id for m in models}
    assert "english" in ids and not {"tts-1", "tts-1-hd", "gpt-4o-mini-tts"} & ids
    assert client().models.retrieve("english").id == "english"
    assert client().models.retrieve("tts-1").id == "english"
    with pytest.raises(openai.NotFoundError):
        client().models.retrieve("no-such-model")


@pytest.mark.parametrize("voice", ["alloy", "echo", "nova", "shimmer", "onyx", "fable", "ash", "coral", "sage", "ballad", "verse", "marin", "cedar"])
def test_openai_voices_work_out_of_the_box(voice):
    audio = client().audio.speech.create(model="tts-1", voice=voice, input="Hi.", response_format="pcm").content
    assert pcm_seconds(audio) > 0.2


@pytest.mark.parametrize("fmt,magic", [("mp3", None), ("opus", b"OggS"), ("flac", b"fLaC"), ("wav", b"RIFF"), ("pcm", None)])
def test_every_format(fmt, magic):
    audio = client().audio.speech.create(model="tts-1", voice="alloy", input=TEXT, response_format=fmt).content
    assert len(audio) > 1000
    if magic:
        assert audio.startswith(magic)
    if fmt == "mp3":
        assert audio[:3] == b"ID3" or (audio[0] == 0xFF and audio[1] & 0xE0 == 0xE0)


def test_aac_is_refused_with_an_openai_error():
    with pytest.raises(openai.BadRequestError) as e:
        client().audio.speech.create(model="tts-1", voice="alloy", input=TEXT, response_format="aac")
    assert e.value.body["param"] == "response_format"


def test_wav_duration_matches_the_text():
    short = client().audio.speech.create(model="tts-1", voice="alloy", input="Yes.", response_format="pcm").content
    long = client().audio.speech.create(model="tts-1", voice="alloy", input=TEXT * 3, response_format="pcm").content
    assert 0.3 < pcm_seconds(short) < 3
    words = len((TEXT * 3).split())
    assert words / 5 < pcm_seconds(long) < words / 1.2


def test_streaming_delivers_audio_before_the_end():
    long_text = " ".join([TEXT] * 6)
    start = time.perf_counter()
    first = None
    chunks = 0
    with client().audio.speech.with_streaming_response.create(model="tts-1", voice="alloy", input=long_text, response_format="pcm") as response:
        for chunk in response.iter_bytes(4096):
            if first is None:
                first = time.perf_counter() - start
            chunks += 1
    total = time.perf_counter() - start
    assert chunks > 3
    assert first < total / 3, (first, total)


def test_sse_stream_format():
    raw = client().audio.speech.with_raw_response.create(model="gpt-4o-mini-tts", voice="alloy", input=TEXT, response_format="pcm", stream_format="sse")
    assert raw.headers["content-type"].startswith("text/event-stream")
    events = [json.loads(line[6:]) for line in raw.text.splitlines() if line.startswith("data: ")]
    deltas = [e for e in events if e["type"] == "speech.audio.delta"]
    assert deltas and events[-1]["type"] == "speech.audio.done"
    assert events[-1]["usage"]["output_tokens"] > 0
    audio = b"".join(base64.b64decode(e["audio"]) for e in deltas)
    assert pcm_seconds(audio) > 1


def test_speed_changes_duration():
    normal = client().audio.speech.create(model="tts-1", voice="alloy", input=TEXT, response_format="pcm", extra_body={"seed": 3}).content
    fast = client().audio.speech.create(model="tts-1", voice="alloy", input=TEXT, response_format="pcm", speed=2.0, extra_body={"seed": 3}).content
    ratio = pcm_seconds(normal) / pcm_seconds(fast)
    assert 1.8 < ratio < 2.2, ratio


def test_seed_makes_audio_reproducible():
    a = client().audio.speech.create(model="english", voice="alba", input=TEXT, response_format="pcm", extra_body={"seed": 7}).content
    b = client().audio.speech.create(model="english", voice="alba", input=TEXT, response_format="pcm", extra_body={"seed": 7}).content
    assert a == b


def test_instructions_are_accepted():
    audio = client().audio.speech.create(model="gpt-4o-mini-tts", voice="coral", input="Okay.", instructions="Speak cheerfully.", response_format="pcm").content
    assert pcm_seconds(audio) > 0.2


def test_french_with_native_and_mapped_voices():
    for voice in ["estelle", "alloy", {"id": "estelle"}]:
        audio = client().audio.speech.create(model="french", voice=voice, input="Bonjour à tous, comment ça va ?", response_format="pcm").content
        assert pcm_seconds(audio) > 0.8


@pytest.mark.parametrize(
    "kwargs,param",
    [
        ({"voice": "alloy", "input": ""}, "input"),
        ({"voice": "nobody-has-this-voice", "input": "Hi."}, "voice"),
        ({"voice": "alloy", "input": "Hi.", "speed": 9}, "speed"),
        ({"voice": "alloy", "input": "x" * 5000}, "input"),
    ],
)
def test_bad_requests_have_openais_error_shape(kwargs, param):
    with pytest.raises(openai.BadRequestError) as e:
        client().audio.speech.create(model="tts-1", **kwargs)
    body = e.value.body
    assert body["param"] == param
    assert body["type"] == "invalid_request_error"
    assert body["message"]


def test_unknown_model_is_a_400():
    with pytest.raises(openai.BadRequestError) as e:
        client().audio.speech.create(model="klingon", voice="alloy", input="Hi.")
    assert e.value.body["param"] == "model"


def test_voices_listing():
    req = urllib.request.Request(f"{BASE_URL}/v1/audio/voices?model=french")
    if API_KEY:
        req.add_header("Authorization", f"Bearer {API_KEY}")
    listing = json.load(urllib.request.urlopen(req))
    assert listing["object"] == "list"
    ids = {v["id"] for v in listing["data"]}
    assert {"alba", "estelle", "jean", "daan"} <= ids
    sample = next(v for v in listing["data"] if v["id"] == "estelle")
    assert sample["type"] == "builtin" and sample["language"] == "fr" and sample["name"] == "Estelle"
    assert listing["default_voice"] == "estelle"


def test_consent_phrases():
    req = urllib.request.Request(f"{BASE_URL}/v1/audio/consent_phrases")
    if API_KEY:
        req.add_header("Authorization", f"Bearer {API_KEY}")
    phrases = json.load(urllib.request.urlopen(req))
    assert {"en", "fr"} <= {p["language"] for p in phrases["data"]}
    assert isinstance(phrases["consent_required"], bool)


def test_concurrent_requests_all_succeed():
    def one(i):
        return pcm_seconds(client().audio.speech.create(model="tts-1", voice="alloy", input=f"Request number {i}.", response_format="pcm").content)

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        durations = list(pool.map(one, range(8)))
    assert all(d > 0.5 for d in durations)


def test_unknown_routes_are_openai_404s():
    req = urllib.request.Request(f"{BASE_URL}/v1/nothing-here")
    if API_KEY:
        req.add_header("Authorization", f"Bearer {API_KEY}")
    with pytest.raises(urllib.error.HTTPError) as e:
        urllib.request.urlopen(req)
    assert e.value.code == 404
    assert "error" in json.load(e.value)


@pytest.mark.skipif(not API_KEY, reason="the server has no key")
def test_a_wrong_or_missing_key_is_refused():
    with pytest.raises(openai.AuthenticationError) as e:
        client("wrong-key").audio.speech.create(model="tts-1", voice="alloy", input="Hi.")
    assert e.value.body["code"] == "invalid_api_key"
    req = urllib.request.Request(f"{BASE_URL}/v1/models")
    with pytest.raises(urllib.error.HTTPError) as e:
        urllib.request.urlopen(req)
    assert e.value.code == 401


def sine_wav(seconds, freq=180.0):
    buf = io.BytesIO()
    with wave.open(buf, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(24000)
        frames = b"".join(
            struct.pack("<h", int(8000 * math.sin(2 * math.pi * freq * i / 24000) * (0.6 + 0.4 * math.sin(i / 3000))))
            for i in range(int(seconds * 24000))
        )
        w.writeframes(frames)
    return buf.getvalue()


@pytest.mark.skipif(not CLONE_MODEL, reason="no model that can clone voices")
def test_voice_cloning_the_openai_way():
    c = client()
    recording = os.environ.get("CLONE_SAMPLE")
    sample = open(recording, "rb").read() if recording else sine_wav(8)
    consent = c.audio.voice_consents.create(name="Tester", language="en", recording=("consent.wav", sine_wav(3), "audio/wav"))
    assert consent.id.startswith("cons_") and consent.object == "audio.voice_consent"
    assert any(x.id == consent.id for x in c.audio.voice_consents.list().data)
    assert c.audio.voice_consents.retrieve(consent.id).name == "Tester"
    assert c.audio.voice_consents.update(consent.id, name="Renamed").name == "Renamed"

    voice = c.audio.voices.create(name="Test voice", audio_sample=("sample.wav", sample, "audio/wav"), consent=consent.id, extra_body={"model": CLONE_MODEL})
    assert voice.id.startswith("voice_") and voice.object == "audio.voice" and voice.type == "audio_sample"

    req = urllib.request.Request(f"{BASE_URL}/v1/audio/voices/{voice.id}")
    if API_KEY:
        req.add_header("Authorization", f"Bearer {API_KEY}")
    detail = json.load(urllib.request.urlopen(req))
    assert detail["sample_duration"] > 2 and CLONE_MODEL in detail["models"]

    for v in [{"id": voice.id}, voice.id]:
        audio = c.audio.speech.create(model=CLONE_MODEL, voice=v, input="Habari yako.", response_format="pcm").content
        assert pcm_seconds(audio) > 0.3

    with pytest.raises(openai.BadRequestError):
        c.audio.voices.create(name="No consent", audio_sample=("s.wav", sample, "audio/wav"), consent="cons_missing")
    with pytest.raises(openai.BadRequestError):
        c.audio.voices.create(name="Too short", audio_sample=("s.wav", sine_wav(1), "audio/wav"), consent=consent.id)

    deleted = c.audio.voices.delete(voice.id)
    assert deleted.deleted and deleted.id == voice.id
    with pytest.raises(openai.NotFoundError):
        c.audio.voices.delete(voice.id)
    assert c.audio.voice_consents.delete(consent.id).deleted
