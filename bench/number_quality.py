"""How well numbers, dates, times and amounts come out: speaks number-heavy sentences, transcribes
them with Whisper, and scores the transcription against how the sentence should be read.

    .venv/bin/python bench/number_quality.py --url http://localhost:8000 --model french --lang fr
    .venv/bin/python bench/number_quality.py ... --no-normalization   # the same, with normalization off

Whisper writes what it hears as digits or as words, so the digits it writes are spelled out with
the `num2words` package (independent of the server) before scoring. Reports the word error rate
against the spoken reference and the share of number phrases heard as expected.
"""

import argparse
import json
import re
import unicodedata
import urllib.request

import numpy as np

# (text, how it should be read, the number phrases to find in what Whisper heard)
SENTENCES = {
    "en": [
        ("On July 4, 1965, at 12:30, 1,000 people came, about 2.5%.",
         "on july fourth nineteen sixty five at twelve thirty one thousand people came about two point five percent",
         ["july fourth", "nineteen sixty five", "twelve thirty", "one thousand people", "two point five percent"]),
        ("Read John 3:16 and verses 1-20 of chapter 5.",
         "read john three sixteen and verses one to twenty of chapter five",
         ["john three sixteen", "one to twenty", "chapter five"]),
        ("Mr. Smith paid $45.99 for 3 books on the 1st of May.",
         "mister smith paid forty five dollars and ninety nine cents for three books on the first of may",
         ["mister smith", "forty five dollars", "ninety nine cents", "three books", "first of may"]),
        ("Dr. Brown was born in 1987 and moved to No. 10 in 2008.",
         "doctor brown was born in nineteen eighty seven and moved to number ten in two thousand eight",
         ["doctor brown", "nineteen eighty seven", "number ten", "two thousand eight"]),
        ("In the 19th century, the population grew from 40 to 60 million.",
         "in the nineteenth century the population grew from forty to sixty million",
         ["nineteenth century", "forty", "sixty million"]),
        ("The train leaves at 6:45 and the ticket costs £12.",
         "the train leaves at six forty five and the ticket costs twelve pounds",
         ["six forty five", "twelve pounds"]),
        ("She finished 2nd out of 150 runners, 3.75 seconds ahead.",
         "she finished second out of one hundred fifty runners three point seven five seconds ahead",
         ["second", "one hundred fifty runners", "three point seven five seconds"]),
        ("The report covers 2010-2020 and lists 1,250 cases.",
         "the report covers twenty ten to twenty twenty and lists one thousand two hundred fifty cases",
         ["twenty ten to twenty twenty", "one thousand two hundred fifty cases"]),
    ],
    "fr": [
        ("Le 25 juillet 1965, à 12h30, 1 000 personnes étaient là, soit 2,5 %.",
         "le vingt cinq juillet mille neuf cent soixante cinq à douze heures trente mille personnes étaient là soit deux virgule cinq pour cent",
         ["vingt cinq juillet", "mille neuf cent soixante cinq", "douze heures trente", "mille personnes", "deux virgule cinq pour cent"]),
        ("Lisez Jean 3:16 et les versets 1-20 du chapitre 5.",
         "lisez jean trois seize et les versets un à vingt du chapitre cinq",
         ["jean trois seize", "un à vingt", "chapitre cinq"]),
        ("Le 1er mai, il a payé 45 € pour 3 livres.",
         "le premier mai il a payé quarante cinq euros pour trois livres",
         ["premier mai", "quarante cinq euros", "trois livres"]),
        ("M. Dupont habite au n° 12 de la rue depuis 2008.",
         "monsieur dupont habite au numéro douze de la rue depuis deux mille huit",
         ["monsieur dupont", "numéro douze", "deux mille huit"]),
        ("Au XXe siècle, la population est passée de 40 à 60 millions.",
         "au vingtième siècle la population est passée de quarante à soixante millions",
         ["vingtième siècle", "quarante", "soixante millions"]),
        ("Le train part à 18:45 et arrive à 21h.",
         "le train part à dix huit heures quarante cinq et arrive à vingt et une heures",
         ["dix huit heures quarante cinq", "vingt et une heures"]),
        ("Elle a fini 2e sur 150 coureurs, avec 3,75 secondes d'avance.",
         "elle a fini deuxième sur cent cinquante coureurs avec trois virgule soixante quinze secondes d'avance",
         ["deuxième", "cent cinquante coureurs", "trois virgule soixante quinze secondes"]),
        ("La facture de 1 250,50 $ est due le 15/03/2024.",
         "la facture de mille deux cent cinquante dollars cinquante est due le quinze mars deux mille vingt quatre",
         ["mille deux cent cinquante dollars cinquante", "quinze mars deux mille vingt quatre"]),
    ],
}

# Whisper follows the style of its prompt: ask it to write numbers in words.
PROMPTS = {
    "en": "On May first, nineteen ninety, at ten fifteen, two hundred people paid twelve dollars.",
    "fr": "Le premier mai mille neuf cent quatre-vingt-dix, à dix heures quinze, deux cents personnes ont payé douze euros.",
}


def words(n, lang, to="cardinal"):
    from num2words import num2words
    return num2words(n, lang=lang, to=to)


def spell_digits(text, lang):
    """Spells out the digits Whisper wrote, the way the reference reads them."""
    point = "point" if lang == "en" else "virgule"
    if lang == "en":
        text = re.sub(r"\$(\d+)\.(\d\d)\b", lambda m: f"{words(int(m[1]), lang)} dollars and {words(int(m[2]), lang)} cents", text)
        text = re.sub(r"\$(\d+)", lambda m: f"{words(int(m[1]), lang)} dollars", text)
        text = re.sub(r"£(\d+)", lambda m: f"{words(int(m[1]), lang)} pounds", text)
        text = re.sub(r"(\d+),(\d{3})\b", r"\1\2", text)
        text = re.sub(r"\b(\d+)(st|nd|rd|th)\b", lambda m: words(int(m[1]), lang, "ordinal"), text)
        text = re.sub(r"\b(1[1-9]\d\d|20\d\d)\b", lambda m: words(int(m[1]), lang, "year"), text)
    else:
        text = re.sub(r"(\d)[   ](\d{3})\b", r"\1\2", text)
        text = re.sub(r"\b1(er|re)\b", "premier", text)
        text = re.sub(r"\b(\d+)(e|ème)\b", lambda m: words(int(m[1]), lang, "ordinal"), text)
        text = re.sub(r"\b(\d+)\s*h\s*(\d\d)\b", lambda m: f"{words(int(m[1]), lang)} heures {words(int(m[2]), lang)}", text)
        text = re.sub(r"\b(\d+)\s*h\b", lambda m: f"{words(int(m[1]), lang)} heures", text)
        unit = {"€": "euros", "$": "dollars"}
        text = re.sub(r"(\d+),(\d\d)\s*([€$])", lambda m: f"{words(int(m[1]), lang)} {unit[m[3]]} {words(int(m[2]), lang)}", text)
        text = re.sub(r"(\d+)\s*€", lambda m: f"{words(int(m[1]), lang)} euros", text)
        text = re.sub(r"(\d+)\s*\$", lambda m: f"{words(int(m[1]), lang)} dollars", text)
    text = re.sub(r"(\d+)\s*%", lambda m: m[1] + (" percent" if lang == "en" else " pour cent"), text)
    text = re.sub(r"(\d+)[.,](\d+)", lambda m: f"{words(int(m[1]), lang)} {point} " + (
        " ".join(words(int(d), lang) for d in m[2]) if lang == "en" else words(int(m[2]), lang)), text)
    text = re.sub(r"(\d+):(\d+)", lambda m: f"{words(int(m[1]), lang)} {words(int(m[2]), lang)}", text)
    return re.sub(r"\d+", lambda m: words(int(m[0]), lang), text)


def normalize(text, lang):
    text = unicodedata.normalize("NFKC", text).lower().replace("’", "'")
    text = spell_digits(text, lang)
    text = text.replace("-", " ")
    text = re.sub(r"[^\w\s']", " ", text)
    tokens = text.split()
    if lang == "en":
        # "one hundred and fifty" and "one hundred fifty" are both right.
        tokens = [t for t in tokens if t != "and"]
    return " ".join(tokens)


def speak(url, key, model, voice, text, normalization):
    body = {"model": model, "voice": voice, "input": text, "response_format": "wav", "seed": 7}
    if not normalization:
        body["text_normalization"] = False
    request = urllib.request.Request(f"{url}/v1/audio/speech", json.dumps(body).encode(), {"Content-Type": "application/json"})
    if key:
        request.add_header("Authorization", f"Bearer {key}")
    pcm = urllib.request.urlopen(request, timeout=300).read()[44:]
    return pcm, len(pcm) / 2 / 24000


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://localhost:8000")
    parser.add_argument("--key", default="")
    parser.add_argument("--model", default="english")
    parser.add_argument("--lang", default="en")
    parser.add_argument("--voice", default=None)
    parser.add_argument("--whisper", default="small")
    parser.add_argument("--no-normalization", action="store_true")
    args = parser.parse_args()

    from faster_whisper import WhisperModel
    import jiwer

    whisper = WhisperModel(args.whisper, device="cpu", compute_type="int8", cpu_threads=8)
    refs, hyps, found, total = [], [], 0, 0
    for text, spoken, phrases in SENTENCES[args.lang]:
        pcm, seconds = speak(args.url, args.key, args.model, args.voice, text, not args.no_normalization)
        audio = np.frombuffer(pcm, dtype=np.int16).astype(np.float32) / 32768
        audio16 = np.interp(np.arange(0, len(audio), 1.5), np.arange(len(audio)), audio).astype(np.float32)
        segments, _ = whisper.transcribe(audio16, language=args.lang, beam_size=5, initial_prompt=PROMPTS[args.lang])
        heard = " ".join(s.text for s in segments).strip()
        ref, hyp = normalize(spoken, args.lang), normalize(heard, args.lang)
        hits = [p for p in phrases if normalize(p, args.lang) in hyp]
        found += len(hits)
        total += len(phrases)
        refs.append(ref)
        hyps.append(hyp)
        print(json.dumps({"seconds": round(seconds, 2), "wer": round(jiwer.wer(ref, hyp), 3), "numbers": f"{len(hits)}/{len(phrases)}", "heard": heard}, ensure_ascii=False))
    print(json.dumps({"model": args.model, "normalization": not args.no_normalization, "wer": round(jiwer.wer(refs, hyps), 4), "number_accuracy": round(found / total, 4), "numbers": f"{found}/{total}", "whisper": args.whisper}))


if __name__ == "__main__":
    main()
