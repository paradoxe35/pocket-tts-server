"""Checks what the server says without listening to it: the duration of each clip against its
text, and the word error rate of a Whisper transcription of it.

    .venv/bin/python bench/quality.py --url http://localhost:8000 --model english --lang en
"""

import argparse
import io
import json
import re
import unicodedata
import urllib.request
import wave

SENTENCES = {
    "en": [
        "The weather is lovely today, so we are going for a walk in the park.",
        "Please remember to turn off the lights before you leave the office.",
        "My brother bought a new bicycle and rides it to school every morning.",
        "The museum opens at nine and closes at six in the evening.",
        "She wrote a long letter to her grandmother who lives by the sea.",
        "Reading books before bed helps many people fall asleep more easily.",
        "The train to London was late because of the heavy snow.",
        "We need eggs, milk, bread and butter from the shop around the corner.",
    ],
    "fr": [
        "Il fait très beau aujourd'hui, alors nous allons nous promener dans le parc.",
        "N'oubliez pas d'éteindre la lumière avant de quitter le bureau.",
        "Mon frère a acheté un nouveau vélo et il va à l'école avec chaque matin.",
        "Le musée ouvre à neuf heures et ferme à six heures du soir.",
        "Elle a écrit une longue lettre à sa grand-mère qui habite au bord de la mer.",
        "Lire des livres avant de dormir aide beaucoup de gens à s'endormir.",
        "Le train pour Paris était en retard à cause de la neige.",
        "Nous avons besoin d'œufs, de lait, de pain et de beurre.",
    ],
    "sw": [
        "Habari za asubuhi, karibu sana nyumbani kwetu.",
        "Leo hali ya hewa ni nzuri, kwa hiyo tutaenda sokoni.",
        "Watoto wanapenda kucheza mpira baada ya shule.",
        "Mama yangu anapika chakula kitamu kila jioni.",
        "Tafadhali funga mlango kabla ya kuondoka ofisini.",
        "Mwalimu aliwafundisha wanafunzi historia ya Afrika.",
        "Ninapenda kusoma vitabu kabla ya kulala usiku.",
        "Treni ya kwenda Mombasa itaondoka saa tatu asubuhi.",
    ],
}


def normalize(text):
    text = unicodedata.normalize("NFKC", text).lower().replace("’", "'")
    text = re.sub(r"[^\w\s']", " ", text)
    return " ".join(text.split())


def speak(url, key, model, voice, text, speed=1.0):
    body = json.dumps({"model": model, "voice": voice, "input": text, "response_format": "wav", "speed": speed}).encode()
    request = urllib.request.Request(f"{url}/v1/audio/speech", body, {"Content-Type": "application/json"})
    if key:
        request.add_header("Authorization", f"Bearer {key}")
    data = urllib.request.urlopen(request, timeout=300).read()
    # The streamed header has open-ended sizes: read the samples after it.
    pcm = data[44:]
    return pcm, len(pcm) / 2 / 24000


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8000")
    parser.add_argument("--key", default="")
    parser.add_argument("--model", default="english")
    parser.add_argument("--lang", default="en")
    parser.add_argument("--voice", default="")
    parser.add_argument("--whisper", default="small")
    parser.add_argument("--speed", type=float, default=1.0)
    parser.add_argument("--save", default="")
    args = parser.parse_args()

    import numpy as np
    from faster_whisper import WhisperModel
    import jiwer

    whisper = WhisperModel(args.whisper, device="cpu", compute_type="int8", cpu_threads=8)
    refs, hyps, rows = [], [], []
    for i, text in enumerate(SENTENCES[args.lang]):
        pcm, seconds = speak(args.url, args.key, args.model, args.voice or None, text, args.speed)
        if args.save:
            with wave.open(f"{args.save}/{args.lang}-{i}.wav", "wb") as w:
                w.setnchannels(1)
                w.setsampwidth(2)
                w.setframerate(24000)
                w.writeframes(pcm)
        audio = np.frombuffer(pcm, dtype=np.int16).astype(np.float32) / 32768
        audio16 = np.interp(np.arange(0, len(audio), 1.5), np.arange(len(audio)), audio).astype(np.float32)
        segments, _ = whisper.transcribe(audio16, language=args.lang, beam_size=5)
        hyp = " ".join(s.text for s in segments).strip()
        words = len(text.split())
        rate = words / max(seconds, 1e-6)
        rows.append({"i": i, "seconds": round(seconds, 2), "words_per_s": round(rate, 2), "wer": round(jiwer.wer(normalize(text), normalize(hyp)), 3), "cer": round(jiwer.cer(normalize(text), normalize(hyp)), 3), "heard": hyp})
        refs.append(normalize(text))
        hyps.append(normalize(hyp))
    for r in rows:
        print(json.dumps(r, ensure_ascii=False))
    wer = jiwer.wer(refs, hyps)
    durations_ok = all(1.0 <= r["words_per_s"] * args.speed ** -1 <= 5.0 for r in rows)
    print(json.dumps({"model": args.model, "lang": args.lang, "voice": args.voice or "default", "speed": args.speed, "wer": round(wer, 4), "cer": round(jiwer.cer(refs, hyps), 4), "whisper": args.whisper, "durations_ok": durations_ok}))


if __name__ == "__main__":
    main()
