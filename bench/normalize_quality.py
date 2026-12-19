"""How well the text normalizer reads what it rewrites, sentence by sentence and by kind of text:
Bible references, abbreviated months, durations, units, amounts, mixed numbers, signs, scores,
times, quarters, decades, ranges of years, postal codes, identifiers, phone numbers, addresses
on the web, versions and street types.

Four steps, so that the speaking can run next to the server and the listening elsewhere:

    # the sentences, with how each should be read, as JSON lines
    python bench/normalize_quality.py export --lang en,fr > sentences.jsonl
    # speak them (standard library only): one WAV a sentence in out/<label>/<voice>/, kept on rerun
    TTS_API_KEY=... python bench/normalize_quality.py speak --url http://localhost:8000 --label v0.1.7 \
        --model french --voice estelle --lang fr --out out
    # transcribe with Whisper and score; with two labels, the sentences the second reads worse
    python bench/normalize_quality.py score --out out --labels v0.1.7,main --lang fr --voice estelle
    # what the normalizer writes, without speaking (all its languages), from the WebAssembly package
    python bench/normalize_quality.py text --wasm target/tts-normalize-wasm --lang de,es

`--sentences file.jsonl` adds sentences ({"id", "lang", "category", "text"}, and "spoken" and
"phrases" when known). Without a spoken reading, a sentence is scored against its own text with
the digits spelled out by `num2words`, the same reference for both versions, so only the
difference between them means something. Scoring needs faster-whisper, num2words and jiwer;
`text` needs Node 18+.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import unicodedata
import urllib.request
import wave
from pathlib import Path

# (kind of text, the text, how it should be read (or the ways it can be read), the phrases to find)
# A phrase can list the ways it can be read, separated by "|".
SENTENCES = {
    "en": [
        ("bible", "Read 1 John 5:18; 6:10 tonight.",
         "read first john five eighteen six ten tonight",
         ["first john|one john", "five eighteen", "six ten"]),
        ("bible", "See Rom. 8:28, 31, 35 and Rev. 22:1-5.",
         "see romans eight twenty eight thirty one thirty five and revelation twenty two one to five",
         ["romans eight twenty eight", "thirty one", "thirty five", "revelation twenty two", "one to five"]),
        ("bible", "II Corinthians 5:17 and Psalm 23:1-6 were read.",
         "second corinthians five seventeen and psalm twenty three one to six were read",
         ["second corinthians five seventeen", "psalm twenty three", "one to six"]),
        ("months", "The meeting moved from Mon, Jan 6 to Fri., Feb. 14, 2025.",
         "the meeting moved from monday january sixth to friday february fourteenth twenty twenty five",
         ["monday january sixth", "friday february fourteenth", "twenty twenty five"]),
        ("months", "We met on 5 Dec. 1965 in Louisville.",
         ["we met on the fifth of december nineteen sixty five in louisville",
          "we met on fifth december nineteen sixty five in louisville"],
         ["fifth december|fifth of december", "nineteen sixty five"]),
        ("durations", "The service lasted 2 hrs 15 mins and the drive took 1h20m.",
         "the service lasted two hours fifteen minutes and the drive took one hour twenty minutes",
         ["two hours fifteen minutes", "one hour twenty minutes"]),
        ("durations", "Boil it for 90 min, then let it rest for 30 s.",
         "boil it for ninety minutes then let it rest for thirty seconds",
         ["ninety minutes", "thirty seconds"]),
        ("units", "He was 6 ft 2 in tall and weighed 180 lbs.",
         "he was six feet two inches tall and weighed one hundred eighty pounds",
         ["six feet two inches", "one hundred eighty pounds"]),
        ("units", "The laptop has 16 GB of memory, a 3.2 GHz chip and a 2 TB disk.",
         "the laptop has sixteen gigabytes of memory a three point two gigahertz chip and a two terabytes disk",
         ["sixteen gigabytes", "three point two gigahertz", "two terabytes|two terabyte"]),
        ("money", "The church raised $1.2M, not $3B, and spent €2.5k.",
         "the church raised one point two million dollars not three billion dollars and spent two thousand five hundred euros",
         ["one point two million dollars", "three billion dollars", "two thousand five hundred euros"]),
        ("money", "Tickets cost $5-10 and the fee is USD 100.",
         "tickets cost five to ten dollars and the fee is one hundred dollars",
         ["five to ten dollars", "one hundred dollars"]),
        ("mixed", "Add 2 1/2 cups of flour and 3/4 cup of sugar.",
         "add two and a half cups of flour and three quarters cup of sugar",
         ["two and a half cups", "three quarters"]),
        ("mixed", "The drought lasted 3 ½ years.",
         "the drought lasted three and a half years",
         ["three and a half years"]),
        ("signs", "We know that 3 x 5 = 15 and 10 - 3 = 7.",
         "we know that three times five equals fifteen and ten minus three equals seven",
         ["three times five equals fifteen", "ten minus three equals seven"]),
        ("signs", "The margin is ±5% and 3 < 4.",
         "the margin is plus or minus five percent and three is less than four",
         ["plus or minus five percent", "three is less than four"]),
        ("multipliers", "The new engine is 1.5x faster and 10× cheaper.",
         "the new engine is one point five times faster and ten times cheaper",
         ["one point five times faster", "ten times cheaper"]),
        ("scores", "He won 6-4, 6-3 and the screen is 16:9.",
         "he won six to four six to three and the screen is sixteen to nine",
         ["six to four", "six to three", "sixteen to nine"]),
        ("scores", "The team won 3-1 on Sunday, at odds of 2:1.",
         "the team won three to one on sunday at odds of two to one",
         ["three to one", "two to one"]),
        ("times", "The race ended at 1:30:45 and the clock showed 13:30:00.",
         "the race ended at one thirty and forty five seconds and the clock showed thirteen thirty",
         ["one thirty and forty five seconds", "thirteen thirty"]),
        ("ampm", "We are open 9am-5pm, and on Sundays 10:30 a.m.-1 p.m.",
         "we are open nine am to five pm and on sundays ten thirty am to one pm",
         ["nine am to five pm", "ten thirty am to one pm"]),
        ("month_year", "Prices rose since Jan 2024 and fell in March 2025.",
         "prices rose since january twenty twenty four and fell in march twenty twenty five",
         ["january twenty twenty four", "march twenty twenty five"]),
        ("quarters", "Sales grew in Q3 2024 and slowed in Q1.",
         "sales grew in the third quarter of twenty twenty four and slowed in the first quarter",
         ["third quarter of twenty twenty four", "first quarter"]),
        ("decades", "Music changed in the 1960s and the late 40's.",
         "music changed in the nineteen sixties and the late forties",
         ["nineteen sixties", "forties"]),
        ("year_ranges", "The war of 1939-45 and the years 2010-2020.",
         ["the war of nineteen thirty nine to forty five and the years twenty ten to twenty twenty",
          "the war of nineteen thirty nine to nineteen forty five and the years twenty ten to twenty twenty"],
         ["nineteen thirty nine to", "forty five", "twenty ten to twenty twenty"]),
        ("postcodes", "She moved to Beverly Hills, CA 90210 last year.",
         ["she moved to beverly hills california nine oh two one oh last year",
          "she moved to beverly hills ca nine zero two one zero last year"],
         ["nine oh two one oh|nine zero two one zero"]),
        ("identifiers", "Order #12345 is in room 4B, flight BA 117.",
         ["order number one two three four five is in room four b flight b a one seventeen",
          "order number one two three four five is in room four b flight b a one one seven",
          "order number twelve thousand three hundred forty five is in room four b flight b a one hundred seventeen"],
         ["order number", "room four b"]),
        ("phones", "Call 555-123-4567 or +1 800 555 0199.",
         ["call five five five one two three four five six seven or plus one eight hundred five five five zero one nine nine",
          "call five five five one two three four five six seven or plus one eight zero zero five five five zero one nine nine"],
         ["five five five one two three four five six seven", "eight hundred|eight zero zero|eight oh oh"]),
        ("emails", "Write to john.smith@example.com for details.",
         "write to john dot smith at example dot com for details",
         ["john dot smith at example dot com"]),
        ("urls", "Visit https://www.example.org/about today.",
         "visit w w w dot example dot org slash about today",
         ["example dot org slash about"]),
        ("versions", "Update to version 2.3.1 or to v1.9.",
         "update to version two point three point one or to version one point nine",
         ["version two point three point one", "version one point nine"]),
        ("streets", "He lived at 1610 Oak Ave. near 125th St.",
         "he lived at sixteen ten oak avenue near one hundred twenty fifth street",
         ["sixteen ten oak avenue", "one hundred twenty fifth street"]),
    ],
    "fr": [
        ("bible", "Lisez I Jean 5:18;6:10 ce soir.",
         ["lisez premier jean cinq dix huit six dix ce soir", "lisez première jean cinq dix huit six dix ce soir"],
         ["premier jean|première jean|première épître de jean", "cinq dix huit", "six dix"]),
        ("bible", "Voyez Rom. 8:28, 31, 35 et Apoc. 22:1-5.",
         "voyez romains huit vingt huit trente et un trente cinq et apocalypse vingt deux un à cinq",
         ["romains huit vingt huit", "trente et un", "trente cinq", "apocalypse vingt deux", "un à cinq"]),
        ("bible", "Comme il est écrit dans Apocalypse 10.7 et Jean 3.16.",
         "comme il est écrit dans apocalypse dix sept et jean trois seize",
         ["apocalypse dix sept", "jean trois seize"]),
        ("months", "La réunion passe du lun. 6 janv. au ven. 14 févr. 2025.",
         "la réunion passe du lundi six janvier au vendredi quatorze février deux mille vingt cinq",
         ["lundi six janvier", "vendredi quatorze février", "deux mille vingt cinq"]),
        ("months", "Il est né le 1er sept. 1909 à Lyon.",
         "il est né le premier septembre mille neuf cent neuf à lyon",
         ["premier septembre", "mille neuf cent neuf"]),
        ("durations", "Le culte a duré 2 h 15 min et le trajet 1h20min.",
         "le culte a duré deux heures quinze minutes et le trajet une heure vingt minutes",
         ["deux heures quinze minutes", "une heure vingt minutes"]),
        ("durations", "Laissez cuire 90 min, puis reposer 30 s.",
         "laissez cuire quatre vingt dix minutes puis reposer trente secondes",
         ["quatre vingt dix minutes", "trente secondes"]),
        ("units", "Il mesurait 1,80 m et pesait 75 kg.",
         ["il mesurait un mètre quatre vingts et pesait soixante quinze kilogrammes",
          "il mesurait un virgule quatre vingts mètre et pesait soixante quinze kilogrammes"],
         ["quatre vingts", "soixante quinze kilogrammes|soixante quinze kilos"]),
        ("units", "L'ordinateur a 16 Go de mémoire et un processeur de 3,2 GHz.",
         "l'ordinateur a seize gigaoctets de mémoire et un processeur de trois virgule deux gigahertz",
         ["seize gigaoctets", "trois virgule deux gigahertz"]),
        ("money", "L'église a reçu 1,2 M€, et non 3 Mds €.",
         "l'église a reçu un virgule deux million d'euros et non trois milliards d'euros",
         ["un virgule deux million", "trois milliards d'euros"]),
        ("money", "Le budget est de 1 k€ ou EUR 100 par mois.",
         "le budget est de mille euros ou cent euros par mois",
         ["mille euros", "cent euros"]),
        ("mixed", "Ajoutez 2 1/2 tasses de farine et 3/4 de tasse de sucre.",
         ["ajoutez deux tasses et demie de farine et trois quarts de tasse de sucre",
          "ajoutez deux et demi tasses de farine et trois quarts de tasse de sucre"],
         ["deux tasses et demie|deux et demi tasses|deux et demie tasses", "trois quarts de tasse"]),
        ("mixed", "La grande période de 3 ½ ans de la tribulation.",
         ["la grande période de trois ans et demi de la tribulation",
          "la grande période de trois et demi ans de la tribulation"],
         ["trois ans et demi|trois et demi ans"]),
        ("signs", "On sait que 3 x 5 = 15 et 10 - 3 = 7.",
         "on sait que trois fois cinq égale quinze et dix moins trois égale sept",
         ["trois fois cinq égale quinze", "dix moins trois égale sept"]),
        ("signs", "La marge d'erreur est de ±5 % et 3 > 2.",
         "la marge d'erreur est de plus ou moins cinq pour cent et trois supérieur à deux",
         ["plus ou moins cinq pour cent", "trois supérieur à deux|trois est supérieur à deux"]),
        ("multipliers", "Prenez-le 1x par jour, c'est 1,5x plus rapide.",
         "prenez le une fois par jour c'est un virgule cinq fois plus rapide",
         ["une fois par jour", "un virgule cinq fois plus rapide"]),
        ("scores", "Ils ont gagné 3-1 dimanche, sur une carte à l'échelle 1:10.",
         "ils ont gagné trois à un dimanche sur une carte à l'échelle un sur dix",
         ["trois à un", "un sur dix"]),
        ("times", "La course s'est terminée à 1:30:45 et le chrono affichait 13:30:00.",
         ["la course s'est terminée à une heure trente minutes quarante cinq secondes et le chrono affichait treize heures trente",
          "la course s'est terminée à une heure trente et quarante cinq secondes et le chrono affichait treize heures trente"],
         ["quarante cinq secondes", "treize heures trente"]),
        ("ranges", "Ouvert 9h-17h, et le dimanche midi-14h.",
         "ouvert neuf heures à dix sept heures et le dimanche midi à quatorze heures",
         ["neuf heures à dix sept heures", "midi à quatorze heures"]),
        ("month_year", "Depuis janv. 2024 et jusqu'en mars 2025.",
         "depuis janvier deux mille vingt quatre et jusqu'en mars deux mille vingt cinq",
         ["janvier deux mille vingt quatre", "mars deux mille vingt cinq"]),
        ("quarters", "Le chiffre a augmenté au T3 2024 et au 3e trimestre 2025.",
         "le chiffre a augmenté au troisième trimestre deux mille vingt quatre et au troisième trimestre deux mille vingt cinq",
         ["troisième trimestre deux mille vingt quatre", "troisième trimestre deux mille vingt cinq"]),
        ("decades", "Dans les années 60 et pendant les années 1950.",
         "dans les années soixante et pendant les années mille neuf cent cinquante",
         ["années soixante", "années mille neuf cent cinquante|années cinquante"]),
        ("year_ranges", "En hiver 1922-23, puis de 1947 à 1953-54.",
         "en hiver mille neuf cent vingt deux à mille neuf cent vingt trois puis de mille neuf cent quarante sept à mille neuf cent cinquante trois à mille neuf cent cinquante quatre",
         ["mille neuf cent vingt deux", "vingt trois", "mille neuf cent quarante sept", "cinquante trois", "cinquante quatre"]),
        ("postcodes", "Écrivez au 75001 Paris ou au 13001 Marseille.",
         ["écrivez au soixante quinze zéro zéro un paris ou au treize zéro zéro un marseille",
          "écrivez au soixante quinze mille un paris ou au treize mille un marseille"],
         ["soixante quinze zéro zéro un|soixante quinze mille un", "treize zéro zéro un|treize mille un"]),
        ("identifiers", "Le dossier n° 00123 est en salle 4B.",
         "le dossier numéro zéro zéro un deux trois est en salle quatre b",
         ["numéro zéro zéro un deux trois", "salle quatre b"]),
        ("identifiers", "Il habite au numéro 13104 de la 125e Rue.",
         "il habite au numéro treize mille cent quatre de la cent vingt cinquième rue",
         ["numéro treize mille cent quatre", "cent vingt cinquième rue"]),
        ("phones", "Appelez le 01 23 45 67 89 ou le +33 6 12 34 56 78.",
         "appelez le zéro un vingt trois quarante cinq soixante sept quatre vingt neuf ou le plus trente trois six douze trente quatre cinquante six soixante dix huit",
         ["zéro un vingt trois quarante cinq soixante sept quatre vingt neuf", "plus trente trois"]),
        ("emails", "Écrivez à jean.dupont@exemple.fr pour plus d'infos.",
         "écrivez à jean point dupont arobase exemple point fr pour plus d'infos",
         ["jean point dupont arobase exemple point fr"]),
        ("urls", "Rendez-vous sur https://www.exemple.org/contact demain.",
         ["rendez vous sur w w w point exemple point org slash contact demain",
          "rendez vous sur w w w point exemple point org barre oblique contact demain"],
         ["exemple point org slash contact|exemple point org barre oblique contact"]),
        ("versions", "Installez la version 2.3.1 ou la v1.9.",
         "installez la version deux point trois point un ou la version un point neuf",
         ["version deux point trois point un", "version un point neuf"]),
        ("streets", "Il habite 12 av. de la Gare, près du 3 bd Voltaire.",
         "il habite douze avenue de la gare près du trois boulevard voltaire",
         ["douze avenue de la gare", "trois boulevard voltaire"]),
        ("brackets", "Il a fait 1 500 milles [2 500 kilomètres] à cheval.",
         "il a fait mille cinq cents milles deux mille cinq cents kilomètres à cheval",
         ["mille cinq cents milles", "deux mille cinq cents kilomètres"]),
        ("times", "Le culte commence à 10:30 heures.",
         "le culte commence à dix heures trente",
         ["dix heures trente"]),
    ],
    "de": [
        ("bible", "Lies 1. Johannes 5,18 und Röm. 8,28.",
         "lies erster johannes fünf achtzehn und römer acht achtundzwanzig",
         ["johannes fünf achtzehn", "römer acht achtundzwanzig"]),
        ("months", "Am Mo., 6. Jan. 2025 beginnt der Kurs.",
         "am montag sechsten januar zweitausendfünfundzwanzig beginnt der kurs",
         ["montag", "sechsten januar", "zweitausendfünfundzwanzig"]),
        ("durations", "Der Flug dauert 2 Std. 15 Min.",
         "der flug dauert zwei stunden fünfzehn minuten",
         ["zwei stunden fünfzehn minuten"]),
        ("units", "Das Paket wiegt 2,5 kg und ist 30 cm lang.",
         "das paket wiegt zwei komma fünf kilogramm und ist dreißig zentimeter lang",
         ["zwei komma fünf kilogramm", "dreißig zentimeter"]),
        ("money", "Die Firma verlor 1,2 Mio. € im Jahr.",
         "die firma verlor eins komma zwei millionen euro im jahr",
         ["eins komma zwei millionen euro"]),
        ("mixed", "Nimm 2 1/2 Tassen Mehl.",
         "nimm zweieinhalb tassen mehl",
         ["zweieinhalb|zwei einhalb"]),
        ("signs", "Es gilt 3 x 5 = 15 und 10 - 3 = 7.",
         "es gilt drei mal fünf gleich fünfzehn und zehn minus drei gleich sieben",
         ["drei mal fünf gleich fünfzehn", "zehn minus drei gleich sieben"]),
        ("multipliers", "Das ist 10x schneller.",
         ["das ist zehnmal schneller", "das ist zehn mal schneller"],
         ["zehnmal|zehn mal"]),
        ("scores", "Bayern gewann 3:1 gegen Köln.",
         "bayern gewann drei zu eins gegen köln",
         ["drei zu eins"]),
        ("times", "Der Zug fährt um 14:30 Uhr und kommt um 16:05:30 an.",
         "der zug fährt um vierzehn uhr dreißig und kommt um sechzehn uhr fünf und dreißig sekunden an",
         ["vierzehn uhr dreißig", "sechzehn uhr fünf"]),
        ("month_year", "Seit März 2024 und im Q3 2024.",
         "seit märz zweitausendvierundzwanzig und im dritten quartal zweitausendvierundzwanzig",
         ["märz zweitausendvierundzwanzig", "dritten quartal"]),
        ("decades", "In den 60er Jahren war alles anders.",
         "in den sechziger jahren war alles anders",
         ["sechziger jahren"]),
        ("year_ranges", "Der Krieg dauerte von 1939-1945.",
         "der krieg dauerte von neunzehnhundertneununddreißig bis neunzehnhundertfünfundvierzig",
         ["neunzehnhundertneununddreißig bis neunzehnhundertfünfundvierzig"]),
        ("postcodes", "Schick es an 10115 Berlin.",
         ["schick es an eins null eins eins fünf berlin", "schick es an zehn eins eins fünf berlin"],
         ["eins null eins eins fünf|zehn eins eins fünf"]),
        ("emails", "Schreib an info@beispiel.de oder besuche www.beispiel.de/kontakt.",
         ["schreib an info at beispiel punkt de oder besuche w w w punkt beispiel punkt de slash kontakt",
          "schreib an info at beispiel punkt de oder besuche w w w punkt beispiel punkt de schrägstrich kontakt"],
         ["info at beispiel punkt de", "beispiel punkt de slash kontakt|beispiel punkt de schrägstrich kontakt"]),
        ("versions", "Installiere Version 2.3.1.",
         "installiere version zwei punkt drei punkt eins",
         ["version zwei punkt drei punkt eins"]),
        ("streets", "Er wohnt in der Hauptstr. 12.",
         "er wohnt in der hauptstraße zwölf",
         ["hauptstraße zwölf"]),
        ("times", "Termin am Mo. 10:30 bei Dr. Weber.",
         ["termin am montag zehn uhr dreißig bei doktor weber", "termin am mo zehn uhr dreißig bei doktor weber"],
         ["zehn uhr dreißig", "doktor weber"]),
    ],
    "es": [
        ("bible", "Lee 1 Juan 5:18 y Rom. 8:28.",
         ["lee primera de juan cinco dieciocho y romanos ocho veintiocho",
          "lee primera juan cinco dieciocho y romanos ocho veintiocho"],
         ["juan cinco dieciocho", "romanos ocho veintiocho"]),
        ("months", "El curso empieza el lun. 6 de ene. de 2025.",
         "el curso empieza el lunes seis de enero de dos mil veinticinco",
         ["lunes seis de enero", "dos mil veinticinco"]),
        ("durations", "El vuelo duró 2 h 15 min.",
         ["el vuelo duró dos horas quince minutos", "el vuelo duró dos horas y quince minutos"],
         ["dos horas quince minutos|dos horas y quince minutos"]),
        ("units", "Pesa 2,5 kg y mide 30 cm.",
         "pesa dos coma cinco kilogramos y mide treinta centímetros",
         ["dos coma cinco kilogramos|dos coma cinco kilos", "treinta centímetros"]),
        ("money", "La empresa perdió 1,2 M€ este año.",
         "la empresa perdió uno coma dos millones de euros este año",
         ["uno coma dos millones de euros"]),
        ("mixed", "Añade 2 1/2 tazas de harina.",
         ["añade dos tazas y media de harina", "añade dos y media tazas de harina"],
         ["dos tazas y media|dos y media tazas|dos y medio tazas"]),
        ("signs", "Sabemos que 3 x 5 = 15 y 10 - 3 = 7.",
         "sabemos que tres por cinco igual a quince y diez menos tres igual a siete",
         ["tres por cinco", "quince", "diez menos tres"]),
        ("multipliers", "Es 10x más rápido.",
         "es diez veces más rápido",
         ["diez veces más rápido"]),
        ("scores", "El Madrid ganó 3-1 el domingo.",
         "el madrid ganó tres a uno el domingo",
         ["tres a uno"]),
        ("times", "El tren sale a las 14:30 y llega a las 16:05:30.",
         ["el tren sale a las catorce treinta y llega a las dieciséis cero cinco y treinta segundos",
          "el tren sale a las catorce y treinta y llega a las dieciséis cinco minutos y treinta segundos"],
         ["catorce treinta|catorce y treinta", "dieciséis"]),
        ("month_year", "Desde mar. 2024 y en el 3er trimestre de 2024.",
         ["desde marzo de dos mil veinticuatro y en el tercer trimestre de dos mil veinticuatro",
          "desde marzo dos mil veinticuatro y en el tercer trimestre de dos mil veinticuatro"],
         ["marzo", "tercer trimestre de dos mil veinticuatro"]),
        ("decades", "En los años 60 todo cambió.",
         "en los años sesenta todo cambió",
         ["años sesenta"]),
        ("year_ranges", "La guerra duró de 1939-1945.",
         "la guerra duró de mil novecientos treinta y nueve a mil novecientos cuarenta y cinco",
         ["mil novecientos treinta y nueve", "mil novecientos cuarenta y cinco"]),
        ("postcodes", "Envíalo a 28013 Madrid.",
         ["envíalo a dos ocho cero uno tres madrid", "envíalo a veintiocho cero trece madrid"],
         ["dos ocho cero uno tres|veintiocho cero trece"]),
        ("emails", "Escribe a info@ejemplo.es o visita www.ejemplo.es/contacto.",
         "escribe a info arroba ejemplo punto es o visita w w w punto ejemplo punto es barra contacto",
         ["info arroba ejemplo punto es", "ejemplo punto es"]),
        ("versions", "Instala la versión 2.3.1.",
         "instala la versión dos punto tres punto uno",
         ["versión dos punto tres punto uno"]),
        ("streets", "Vive en la Avda. de la Constitución 12.",
         "vive en la avenida de la constitución doce",
         ["avenida de la constitución doce"]),
    ],
    "it": [
        ("bible", "Leggi 1 Giovanni 5,18 e Rom 8,28.",
         ["leggi prima giovanni cinque diciotto e romani otto ventotto",
          "leggi prima lettera di giovanni cinque diciotto e romani otto ventotto"],
         ["giovanni cinque diciotto", "romani otto ventotto"]),
        ("months", "Il corso inizia lun. 6 gen. 2025.",
         "il corso inizia lunedì sei gennaio duemilaventicinque",
         ["lunedì sei gennaio", "duemilaventicinque"]),
        ("durations", "Il volo è durato 2 h 15 min.",
         ["il volo è durato due ore quindici minuti", "il volo è durato due ore e quindici minuti"],
         ["due ore quindici minuti|due ore e quindici minuti"]),
        ("units", "Pesa 2,5 kg ed è lungo 30 cm.",
         "pesa due virgola cinque chilogrammi ed è lungo trenta centimetri",
         ["due virgola cinque chilogrammi|due virgola cinque chili", "trenta centimetri"]),
        ("money", "L'azienda ha perso 1,2 M€.",
         "l'azienda ha perso uno virgola due milioni di euro",
         ["uno virgola due milioni di euro"]),
        ("mixed", "Aggiungi 2 1/2 tazze di farina.",
         ["aggiungi due tazze e mezza di farina", "aggiungi due e mezzo tazze di farina"],
         ["due tazze e mezza|due e mezzo tazze|due e mezza tazze"]),
        ("signs", "Sappiamo che 3 x 5 = 15 e 10 - 3 = 7.",
         ["sappiamo che tre per cinque uguale quindici e dieci meno tre uguale sette",
          "sappiamo che tre per cinque uguale a quindici e dieci meno tre uguale a sette"],
         ["tre per cinque", "dieci meno tre"]),
        ("multipliers", "È 10x più veloce.",
         "è dieci volte più veloce",
         ["dieci volte più veloce"]),
        ("scores", "La Juventus ha vinto 3-1.",
         "la juventus ha vinto tre a uno",
         ["tre a uno"]),
        ("times", "Il treno parte alle 14:30 e arriva alle 16:05:30.",
         ["il treno parte alle quattordici e trenta e arriva alle sedici e cinque e trenta secondi",
          "il treno parte alle quattordici e trenta e arriva alle sedici cinque minuti e trenta secondi"],
         ["quattordici e trenta|quattordici trenta", "sedici"]),
        ("month_year", "Da mar. 2024 e nel 3° trimestre 2024.",
         "da marzo duemilaventiquattro e nel terzo trimestre duemilaventiquattro",
         ["marzo duemilaventiquattro", "terzo trimestre"]),
        ("decades", "Negli anni '60 tutto cambiò.",
         "negli anni sessanta tutto cambiò",
         ["anni sessanta"]),
        ("year_ranges", "La guerra durò dal 1939-1945.",
         "la guerra durò dal millenovecentotrentanove al millenovecentoquarantacinque",
         ["millenovecentotrentanove", "millenovecentoquarantacinque"]),
        ("postcodes", "Spediscilo a 00184 Roma.",
         "spediscilo a zero zero uno otto quattro roma",
         ["zero zero uno otto quattro"]),
        ("emails", "Scrivi a info@esempio.it o visita www.esempio.it/contatti.",
         ["scrivi a info chiocciola esempio punto it o visita w w w punto esempio punto it slash contatti",
          "scrivi a info chiocciola esempio punto it o visita w w w punto esempio punto it barra contatti"],
         ["info chiocciola esempio punto it", "esempio punto it"]),
        ("versions", "Installa la versione 2.3.1.",
         "installa la versione due punto tre punto uno",
         ["versione due punto tre punto uno"]),
        ("streets", "Abita in P.za Garibaldi 12, vicino a V.le Mazzini.",
         "abita in piazza garibaldi dodici vicino a viale mazzini",
         ["piazza garibaldi dodici", "viale mazzini"]),
    ],
    "pt": [
        ("bible", "Leia 1 João 5:18 e Rom. 8:28.",
         ["leia primeira joão cinco dezoito e romanos oito vinte e oito",
          "leia primeira de joão cinco dezoito e romanos oito vinte e oito"],
         ["joão cinco dezoito", "romanos oito vinte e oito"]),
        ("months", "O curso começa seg., 6 de jan. de 2025.",
         "o curso começa segunda feira seis de janeiro de dois mil e vinte e cinco",
         ["seis de janeiro", "dois mil e vinte e cinco"]),
        ("durations", "O voo durou 2 h 15 min.",
         "o voo durou duas horas e quinze minutos",
         ["duas horas e quinze minutos|duas horas quinze minutos"]),
        ("units", "Pesa 2,5 kg e mede 30 cm.",
         "pesa dois vírgula cinco quilogramas e mede trinta centímetros",
         ["dois vírgula cinco quilogramas|dois vírgula cinco quilos", "trinta centímetros"]),
        ("money", "A empresa perdeu 1,2 M€.",
         "a empresa perdeu um vírgula dois milhões de euros",
         ["um vírgula dois milhões de euros|um vírgula dois milhão de euros"]),
        ("mixed", "Junte 2 1/2 xícaras de farinha.",
         ["junte duas xícaras e meia de farinha", "junte dois e meio xícaras de farinha"],
         ["duas xícaras e meia|dois e meio xícaras|duas e meia xícaras"]),
        ("signs", "Sabemos que 3 x 5 = 15 e 10 - 3 = 7.",
         "sabemos que três vezes cinco igual a quinze e dez menos três igual a sete",
         ["três vezes cinco", "dez menos três"]),
        ("multipliers", "É 10x mais rápido.",
         "é dez vezes mais rápido",
         ["dez vezes mais rápido"]),
        ("scores", "O Benfica venceu por 3-1.",
         "o benfica venceu por três a um",
         ["três a um"]),
        ("times", "O comboio parte às 14:30 e chega às 16:05:30.",
         ["o comboio parte às catorze e trinta e chega às dezasseis e cinco e trinta segundos",
          "o comboio parte às quatorze e trinta e chega às dezesseis cinco minutos e trinta segundos"],
         ["catorze e trinta|quatorze e trinta|catorze horas e trinta", "dezasseis|dezesseis"]),
        ("month_year", "Desde mar. 2024 e no 3.º trimestre de 2024.",
         ["desde março de dois mil e vinte e quatro e no terceiro trimestre de dois mil e vinte e quatro",
          "desde março dois mil e vinte e quatro e no terceiro trimestre de dois mil e vinte e quatro"],
         ["março", "terceiro trimestre"]),
        ("decades", "Nos anos 60 tudo mudou.",
         "nos anos sessenta tudo mudou",
         ["anos sessenta"]),
        ("year_ranges", "A guerra durou de 1939-1945.",
         "a guerra durou de mil novecentos e trinta e nove a mil novecentos e quarenta e cinco",
         ["mil novecentos e trinta e nove", "mil novecentos e quarenta e cinco"]),
        ("postcodes", "Envie para 1000-001 Lisboa.",
         "envie para um zero zero zero zero zero um lisboa",
         ["um zero zero zero|mil"]),
        ("emails", "Escreva para contato@exemplo.com.br ou visite www.exemplo.pt/contato.",
         "escreva para contato arroba exemplo ponto com ponto br ou visite w w w ponto exemplo ponto pt barra contato",
         ["contato arroba exemplo ponto com ponto br", "exemplo ponto pt"]),
        ("versions", "Instale a versão 2.3.1.",
         "instale a versão dois ponto três ponto um",
         ["versão dois ponto três ponto um"]),
        ("streets", "Mora na Av. Paulista, 1578, perto da R. Augusta.",
         "mora na avenida paulista mil quinhentos e setenta e oito perto da rua augusta",
         ["avenida paulista", "rua augusta"]),
    ],
    "nl": [
        ("bible", "Lees 1 Johannes 5:18 en Rom. 8:28.",
         "lees eerste johannes vijf achttien en romeinen acht achtentwintig",
         ["johannes vijf achttien", "romeinen acht achtentwintig"]),
        ("months", "De cursus begint ma 6 jan. 2025.",
         "de cursus begint maandag zes januari tweeduizend vijfentwintig",
         ["maandag zes januari", "tweeduizend vijfentwintig|tweeduizendvijfentwintig"]),
        ("durations", "De vlucht duurde 2 u 15 min.",
         "de vlucht duurde twee uur vijftien minuten",
         ["twee uur vijftien minuten|twee uur en vijftien minuten"]),
        ("units", "Het weegt 2,5 kg en is 30 cm lang.",
         "het weegt twee komma vijf kilogram en is dertig centimeter lang",
         ["twee komma vijf kilogram|twee komma vijf kilo", "dertig centimeter"]),
        ("money", "Het bedrijf verloor 1,2 M€.",
         ["het bedrijf verloor een komma twee miljoen euro", "het bedrijf verloor één komma twee miljoen euro"],
         ["een komma twee miljoen euro|één komma twee miljoen euro"]),
        ("mixed", "Voeg 2 1/2 kopje bloem toe.",
         "voeg tweeënhalf kopje bloem toe",
         ["tweeënhalf|twee en een half|twee en half"]),
        ("signs", "We weten dat 3 x 5 = 15 en 10 - 3 = 7.",
         ["we weten dat drie keer vijf is vijftien en tien min drie is zeven",
          "we weten dat drie keer vijf is gelijk aan vijftien en tien min drie is gelijk aan zeven"],
         ["drie keer vijf|drie maal vijf", "tien min drie|tien minus drie"]),
        ("multipliers", "Het is 10x sneller.",
         "het is tien keer sneller",
         ["tien keer sneller|tienmaal sneller"]),
        ("scores", "Ajax won met 3-1.",
         "ajax won met drie één",
         ["drie één|drie tegen één|drie een"]),
        ("times", "De trein vertrekt om 14:30 uur en komt aan om 16:05:30.",
         "de trein vertrekt om veertien uur dertig en komt aan om zestien uur vijf en dertig seconden",
         ["veertien uur dertig", "zestien uur vijf"]),
        ("month_year", "Sinds mrt. 2024 en in het 3e kwartaal van 2024.",
         "sinds maart tweeduizend vierentwintig en in het derde kwartaal van tweeduizend vierentwintig",
         ["maart tweeduizend vierentwintig|maart tweeduizendvierentwintig", "derde kwartaal"]),
        ("decades", "In de jaren 60 veranderde alles.",
         "in de jaren zestig veranderde alles",
         ["jaren zestig"]),
        ("year_ranges", "De oorlog duurde van 1939-1945.",
         ["de oorlog duurde van negentien negenendertig tot negentien vijfenveertig",
          "de oorlog duurde van negentiennegenendertig tot negentienvijfenveertig"],
         ["negentien negenendertig|negentiennegenendertig", "negentien vijfenveertig|negentienvijfenveertig"]),
        ("postcodes", "Stuur het naar 1012 AB Amsterdam.",
         ["stuur het naar tien twaalf a b amsterdam", "stuur het naar een nul een twee a b amsterdam"],
         ["tien twaalf|een nul een twee|duizend twaalf"]),
        ("emails", "Mail naar info@voorbeeld.nl of ga naar www.voorbeeld.nl/contact.",
         ["mail naar info apenstaartje voorbeeld punt nl of ga naar w w w punt voorbeeld punt nl slash contact",
          "mail naar info apenstaartje voorbeeld punt nl of ga naar w w w punt voorbeeld punt nl schuine streep contact"],
         ["info apenstaartje voorbeeld punt nl|info at voorbeeld punt nl", "voorbeeld punt nl"]),
        ("versions", "Installeer versie 2.3.1.",
         ["installeer versie twee punt drie punt een", "installeer versie twee punt drie punt één"],
         ["versie twee punt drie punt een|versie twee punt drie punt één"]),
        ("streets", "Hij woont in de Kerkstr. 12.",
         "hij woont in de kerkstraat twaalf",
         ["kerkstraat twaalf"]),
    ],
    "sw": [
        ("times", "Basi linaondoka 07:00 kesho.",
         "basi linaondoka saa moja asubuhi kesho",
         ["saa moja asubuhi"]),
        ("times", "Ofisi iko wazi 9:00-17:00 kila siku.",
         "ofisi iko wazi saa tatu asubuhi hadi saa kumi na moja jioni kila siku",
         ["saa tatu asubuhi", "saa kumi na moja jioni"]),
        ("times", "Ibada ni 10:00 Jumapili.",
         "ibada ni saa nne jumapili",
         ["saa nne"]),
        ("times", "Mkutano utaanza saa 2:30 usiku.",
         "mkutano utaanza saa mbili na nusu usiku",
         ["saa mbili na nusu usiku"]),
        ("times", "Treni inafika 19:30 na darasa linaanza 08:45.",
         "treni inafika saa moja na nusu usiku na darasa linaanza saa tatu kasorobo asubuhi",
         ["saa moja na nusu usiku", "saa tatu kasorobo asubuhi"]),
        ("numbers", "Alilipa 1.000 kwa chai.",
         "alilipa elfu moja kwa chai",
         ["elfu moja"]),
        ("numbers", "Watu 25.000 walihudhuria mkutano.",
         "watu elfu ishirini na tano walihudhuria mkutano",
         ["elfu ishirini na tano"]),
        ("numbers", "Bei ni 2 500 shilingi.",
         "bei ni elfu mbili mia tano shilingi",
         ["elfu mbili mia tano shilingi"]),
        ("mixed", "Ongeza 2 1/2 vikombe vya unga.",
         "ongeza mbili na nusu vikombe vya unga",
         ["mbili na nusu"]),
        ("mixed", "Wanafunzi 3/4 walifaulu mtihani.",
         "wanafunzi robo tatu walifaulu mtihani",
         ["robo tatu"]),
        ("numbers", "Ukuaji ulikuwa 2.5% mwaka huu.",
         "ukuaji ulikuwa asilimia mbili nukta tano mwaka huu",
         ["asilimia mbili nukta tano"]),
        ("ordinals", "Yeye yuko Kidato IV sasa.",
         "yeye yuko kidato cha nne sasa",
         ["kidato cha nne"]),
        ("ordinals", "Papa Yohane Paulo II alitembelea Kenya.",
         "papa yohane paulo wa pili alitembelea kenya",
         ["paulo wa pili"]),
        ("ordinals", "Mkutano 2nd utafanyika kesho.",
         "mkutano wa pili utafanyika kesho",
         ["mkutano wa pili"]),
        ("money", "Tiketi ni KSh 1,500 tu.",
         "tiketi ni shilingi za kenya elfu moja mia tano tu",
         ["shilingi za kenya elfu moja mia tano"]),
        ("money", "Nililipa TSh 5,000 sokoni.",
         "nililipa shilingi za tanzania elfu tano sokoni",
         ["shilingi za tanzania elfu tano"]),
        ("money", "Mkate ni 5000 FC huko Kinshasa.",
         "mkate ni faranga za kongo elfu tano huko kinshasa",
         ["faranga za kongo elfu tano"]),
        ("money", "Walipokea $1.5 milioni mwaka jana.",
         "walipokea dola milioni moja nukta tano mwaka jana",
         ["dola milioni moja nukta tano"]),
        ("bible", "Soma Yoh 3:16 leo.",
         "soma yohana tatu kumi na sita leo",
         ["yohana tatu kumi na sita"]),
        ("bible", "Yohana 3:16 na 4:12 zinasema hivyo.",
         "yohana tatu kumi na sita na nne kumi na mbili zinasema hivyo",
         ["yohana tatu kumi na sita", "nne kumi na mbili"]),
        ("bible", "Leteni zaka kamili, Mal 3:10.",
         "leteni zaka kamili malaki tatu kumi",
         ["malaki tatu kumi"]),
        ("bible", "Rum. 8:28 inatutia moyo.",
         "warumi nane ishirini na nane inatutia moyo",
         ["warumi nane ishirini na nane"]),
        ("bible", "1 Kor 13:4 inasema upendo huvumilia.",
         "wakorintho wa kwanza kumi na tatu nne inasema upendo huvumilia",
         ["wakorintho wa kwanza", "kumi na tatu nne"]),
        ("dates", "Alizaliwa tarehe 25/07/1965 Tanganyika.",
         "alizaliwa tarehe ishirini na tano julai elfu moja mia tisa sitini na tano tanganyika",
         ["ishirini na tano julai", "elfu moja mia tisa sitini na tano"]),
        ("abbreviations", "Mwl. Nyerere na Dkt. Mwakyembe walikutana.",
         "mwalimu nyerere na daktari mwakyembe walikutana",
         ["mwalimu nyerere", "daktari mwakyembe"]),
        ("phones", "Piga simu 0712 345 678 sasa.",
         "piga simu sifuri saba moja mbili tatu nne tano sita saba nane sasa",
         ["sifuri saba moja mbili", "tatu nne tano", "sita saba nane"]),
        ("units", "Shamba liko 5 km kutoka mjini.",
         "shamba liko kilomita tano kutoka mjini",
         ["kilomita tano"]),
    ],
}

AUDIO_LANGUAGES = ("en", "fr", "sw")

# Whisper follows the style of its prompt: ask it to write numbers in words.
PROMPTS = {
    "en": "On May first, nineteen ninety, at ten fifteen, two hundred people paid twelve dollars.",
    "fr": "Le premier mai mille neuf cent quatre-vingt-dix, à dix heures quinze, deux cents personnes ont payé douze euros.",
    "sw": "Saa tatu asubuhi, watu mia mbili walilipa shilingi elfu moja, asilimia kumi na tano.",
}

NODE_NORMALIZER = """
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
const { init } = await import(pathToFileURL(join(process.argv[1], "tts_normalize.js")));
const normalizer = await init();
for await (const line of createInterface({ input: process.stdin })) {
  const { lang, text } = JSON.parse(line);
  console.log(JSON.stringify(normalizer.normalize(text, lang)));
}
"""


def sentences(langs, extra_files=(), match=""):
    """The sentences of these languages, built in and from the --sentences files, as dicts; with
    `match`, those whose id or kind of text it finds."""
    rows = []
    for lang in langs:
        counts = {}
        for category, text, spoken, phrases in SENTENCES.get(lang, []):
            counts[category] = counts.get(category, 0) + 1
            rows.append({"id": f"{lang}-{category}-{counts[category]}", "lang": lang, "category": category,
                         "text": text, "spoken": spoken if isinstance(spoken, list) else [spoken], "phrases": phrases})
    for path in extra_files:
        for line in open(path, encoding="utf-8"):
            row = json.loads(line)
            if row["lang"] in langs:
                spoken = row.get("spoken")
                rows.append({"id": row["id"], "lang": row["lang"], "category": row.get("category", "extra"),
                             "text": row["text"], "spoken": spoken if isinstance(spoken, list) else [spoken] if spoken else [],
                             "phrases": row.get("phrases", [])})
    return [r for r in rows if re.search(match, f"{r['id']} {r['category']}")]


def words(n, lang, to="cardinal"):
    from num2words import num2words
    return num2words(n, lang=lang, to=to)


SW_UNITS = ["sifuri", "moja", "mbili", "tatu", "nne", "tano", "sita", "saba", "nane", "tisa"]
SW_TENS = ["", "kumi", "ishirini", "thelathini", "arobaini", "hamsini", "sitini", "sabini", "themanini", "tisini"]


def sw_words(n):
    """A Swahili cardinal (num2words has no Swahili): 126 "mia moja ishirini na sita"."""
    def below_thousand(n):
        hundreds, rest = divmod(n, 100)
        parts = [f"mia {SW_UNITS[hundreds]}"] if hundreds else []
        tens, units = divmod(rest, 10)
        if tens and units:
            parts.append(f"{SW_TENS[tens]} na {SW_UNITS[units]}")
        elif tens:
            parts.append(SW_TENS[tens])
        elif units:
            parts.append(("na " if hundreds else "") + SW_UNITS[units])
        return " ".join(parts)

    if n == 0:
        return SW_UNITS[0]
    parts = []
    for size, name in ((10**9, "bilioni"), (10**6, "milioni"), (1000, "elfu")):
        count, n = divmod(n, size)
        if count:
            parts.append(f"{name} {below_thousand(count)}")
    if n:
        last = below_thousand(n)
        parts.append(last if not parts or n >= 100 or last.startswith("na ") else f"na {last}")
    return " ".join(parts)


def spell_digits(text, lang):
    """Spells out the digits Whisper wrote, the way the reference reads them (en, fr and sw)."""
    if lang == "sw":
        text = re.sub(r"(\d)[ .,](\d{3})\b", r"\1\2", text)
        text = re.sub(r"(\d)[ .,](\d{3})\b", r"\1\2", text)
        text = re.sub(r"(\d+)[.,](\d+)\s*%", lambda m: f"asilimia {sw_words(int(m[1]))} nukta " + " ".join(SW_UNITS[int(d)] for d in m[2]), text)
        text = re.sub(r"(\d+)\s*%", lambda m: f"asilimia {sw_words(int(m[1]))}", text)
        text = re.sub(r"(\d+):00\b", lambda m: sw_words(int(m[1])), text)
        text = re.sub(r"(\d+)[.,](\d+)", lambda m: f"{sw_words(int(m[1]))} nukta " + " ".join(SW_UNITS[int(d)] for d in m[2]), text)
        return re.sub(r"\d+", lambda m: sw_words(int(m[0])), text)
    point = "point" if lang == "en" else "virgule"
    if lang == "en":
        text = re.sub(r"\$(\d+)\.(\d\d)\b", lambda m: f"{words(int(m[1]), lang)} dollars and {words(int(m[2]), lang)} cents", text)
        text = re.sub(r"\$(\d+)", lambda m: f"{words(int(m[1]), lang)} dollars", text)
        text = re.sub(r"£(\d+)", lambda m: f"{words(int(m[1]), lang)} pounds", text)
        text = re.sub(r"€(\d+)", lambda m: f"{words(int(m[1]), lang)} euros", text)
        text = re.sub(r"(\d+),(\d{3})\b", r"\1\2", text)
        text = re.sub(r"\b(\d+)(st|nd|rd|th)\b", lambda m: words(int(m[1]), lang, "ordinal"), text)
        text = re.sub(r"\b(\d+)'?s\b", lambda m: re.sub(r"y$", "ies", words(int(m[1]), lang, "year")) if len(m[1]) == 4 else
                      re.sub(r"y$", "ies", words(int(m[1]), lang)), text)
        text = re.sub(r"\b(1[1-9]\d\d|20\d\d)\b", lambda m: words(int(m[1]), lang, "year"), text)
    else:
        text = re.sub(r"(\d)[   ](\d{3})\b", r"\1\2", text)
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


def roman(numeral):
    values = {"I": 1, "V": 5, "X": 10, "L": 50, "C": 100}
    total = 0
    for i, c in enumerate(numeral):
        v = values[c]
        total += -v if i + 1 < len(numeral) and values[numeral[i + 1]] > v else v
    return total


def normalize(text, lang, spell=True):
    """Lowercase words without punctuation; with `spell`, the digits spelled out (en and fr)."""
    text = unicodedata.normalize("NFKC", text)
    if spell and lang in ("en", "fr"):
        # After a name, as in "Genesis 1.11", Whisper writes a chapter and verse with a point.
        text = re.sub(r"\b(?!Version)([A-ZÉ][a-zéèë]+\.?\s+)(\d{1,3})\.(\d{1,3})\b(?![.,]\d)",
                      lambda m: f"{m[1]}{words(int(m[2]), lang)} {words(int(m[3]), lang)}", text)
        # And a chapter in Roman numerals: "Matthieu XIII, 1".
        text = re.sub(r"\b([A-ZÉ][a-zéèë]+\.?\s+)([IVXLC]+(?:-[IVXLC]+)?)\b(?=[,.:; ]|$)",
                      lambda m: m[1] + " ".join(words(roman(r), lang) for r in m[2].split("-")), text)
    text = text.lower().replace("’", "'")
    if lang == "en":
        text = re.sub(r"\b([ap])\.? ?m\b\.?", r"\1m", text)
    if spell and lang in PROMPTS:
        text = spell_digits(text, lang)
    text = re.sub(r"[-‐–—]", " ", text)
    text = re.sub(r"[^\w\s']", " ", text)
    tokens = text.split()
    if lang == "en":
        # "one hundred and fifty" and "one hundred fifty" are both right.
        tokens = [t for t in tokens if t != "and"]
    return " ".join(tokens)


def score_text(row, heard, spell=True):
    """The word error rate of `heard` against the closest reading and the phrases found in it."""
    import jiwer

    lang = row["lang"]
    hyp = normalize(heard, lang, spell)
    refs = [normalize(s, lang) for s in row["spoken"]] or [normalize(row["text"], lang)]
    wer = min(jiwer.wer(ref, hyp) if hyp else 1.0 for ref in refs)
    padded = f" {hyp} "
    hits = [p for p in row["phrases"] if any(f" {normalize(a, lang)} " in padded for a in p.split("|"))]
    return round(wer, 4), hits


def speak(url, key, model, voice, text):
    body = {"model": model, "voice": voice, "input": text, "response_format": "wav", "seed": 7}
    request = urllib.request.Request(f"{url}/v1/audio/speech", json.dumps(body).encode(), {"Content-Type": "application/json"})
    if key:
        request.add_header("Authorization", f"Bearer {key}")
    # The streamed header has open-ended sizes: keep the samples after it.
    return urllib.request.urlopen(request, timeout=600).read()[44:]


def cmd_export(args):
    for row in sentences(args.lang.split(","), args.sentences):
        print(json.dumps(row, ensure_ascii=False))


def cmd_speak(args):
    import time

    key = os.environ.get("TTS_API_KEY", "")
    folder = Path(args.out) / args.label / args.voice
    folder.mkdir(parents=True, exist_ok=True)
    rows = sentences([args.lang], args.sentences, args.match)[: args.limit or None]
    started, spoken = time.monotonic(), 0
    for row in rows:
        path = folder / f"{row['id']}.wav"
        if path.exists():
            continue
        for attempt in range(3):
            try:
                pcm = speak(args.url, key, args.model, args.voice, row["text"])
                break
            except OSError as e:
                if attempt == 2:
                    raise
                print(f"{row['id']}: {e}, retrying", file=sys.stderr)
                time.sleep(10)
        tmp = path.with_suffix(".tmp")
        with wave.open(str(tmp), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(24000)
            w.writeframes(pcm)
        tmp.rename(path)
        spoken += 1
        if args.pause:
            time.sleep(args.pause)
    print(json.dumps({"label": args.label, "voice": args.voice, "lang": args.lang, "spoken": spoken,
                      "sentences": len(rows), "seconds": round(time.monotonic() - started, 1)}))


def summarize(rows, key):
    groups = {}
    for r in rows:
        groups.setdefault(key(r), []).append(r)
    out = {}
    for k, rs in sorted(groups.items()):
        phrases = sum(r["phrases"] for r in rs)
        out[k] = {"sentences": len(rs), "wer": round(sum(r["wer"] for r in rs) / len(rs), 4),
                  "phrases": f"{sum(r['hits'] for r in rs)}/{phrases}",
                  "phrase_rate": round(sum(r["hits"] for r in rs) / phrases, 4) if phrases else None}
    return out


def report(rows, labels, by_category=True):
    """Prints the summary of each label and, with two, the sentences the second reads worse."""
    for label in labels:
        mine = [r for r in rows if r["label"] == label]
        print(json.dumps({"label": label, "overall": summarize(mine, lambda r: r["lang"])}, ensure_ascii=False))
        if by_category:
            for k, v in summarize(mine, lambda r: f"{r['lang']}/{r['category']}").items():
                print(json.dumps({"label": label, "group": k, **v}, ensure_ascii=False))
    if len(labels) == 2:
        old = {(r["voice"], r["id"]): r for r in rows if r["label"] == labels[0]}
        worse, better = [], 0
        for r in rows:
            o = old.get((r["voice"], r["id"]))
            if r["label"] != labels[1] or not o:
                continue
            if r["hits"] < o["hits"] or (r["hits"] == o["hits"] and r["wer"] > o["wer"] + 0.05):
                worse.append((o, r))
            elif r["hits"] > o["hits"] or r["wer"] < o["wer"] - 0.05:
                better += 1
        print(json.dumps({"compared": len(old), "better": better, "worse": len(worse)}))
        for o, r in worse:
            print(json.dumps({"worse": r["id"], "voice": r["voice"], "text": r["text"],
                              labels[0]: {"wer": o["wer"], "hits": o["hits"], "heard": o["heard"]},
                              labels[1]: {"wer": r["wer"], "hits": r["hits"], "heard": r["heard"]}}, ensure_ascii=False))


def cmd_score(args):
    import numpy as np
    from faster_whisper import WhisperModel

    whisper = WhisperModel(args.whisper, device="cpu", compute_type="int8", cpu_threads=args.threads)
    labels = args.labels.split(",")
    rows = []
    out = open(args.save, "w", encoding="utf-8") if args.save else None
    for voice in args.voice.split(","):
        for row in sentences([args.lang], args.sentences, args.match):
            # The same text gives the same audio, give or take a step of the last bit, which can
            # still tip Whisper ("Second" or "2"): hear such clips once, so only a change of
            # reading makes a difference.
            heard_clips = []
            for label in labels:
                path = Path(args.out) / label / voice / f"{row['id']}.wav"
                if not path.exists():
                    continue
                with wave.open(str(path)) as w:
                    pcm = w.readframes(w.getnframes())
                audio = np.frombuffer(pcm, dtype=np.int16)
                same = next((h for a, h in heard_clips if len(a) == len(audio) and np.abs(a.astype(np.int32) - audio).max() <= 2), None)
                if same is None:
                    samples = audio.astype(np.float32) / 32768
                    audio16 = np.interp(np.arange(0, len(samples), 1.5), np.arange(len(samples)), samples).astype(np.float32)
                    segments, _ = whisper.transcribe(audio16, language=args.lang, beam_size=5, initial_prompt=PROMPTS.get(args.lang))
                    same = " ".join(s.text for s in segments).strip()
                    heard_clips.append((audio, same))
                heard = same
                wer, hits = score_text(row, heard)
                result = {"label": label, "voice": voice, "id": row["id"], "lang": row["lang"], "category": row["category"],
                          "seconds": round(len(pcm) / 2 / 24000, 2), "audio": hashlib.sha1(pcm).hexdigest()[:12], "wer": wer,
                          "hits": len(hits), "phrases": len(row["phrases"]), "text": row["text"], "heard": heard}
                rows.append(result)
                if out:
                    out.write(json.dumps(result, ensure_ascii=False) + "\n")
                    out.flush()
    report(rows, labels)


def cmd_text(args):
    langs = args.lang.split(",")
    rows = sentences(langs, args.sentences)
    labels = []
    results = []
    for package in args.wasm:
        label = Path(package).name
        labels.append(label)
        lines = "".join(json.dumps({"lang": r["lang"], "text": r["text"]}, ensure_ascii=False) + "\n" for r in rows)
        done = subprocess.run(["node", "--input-type=module", "-e", NODE_NORMALIZER, str(Path(package).resolve())],
                              input=lines, capture_output=True, text=True, check=True)
        for row, line in zip(rows, done.stdout.splitlines()):
            written = json.loads(line)
            wer, hits = score_text(row, written, spell=False)
            result = {"label": label, "voice": "text", "id": row["id"], "lang": row["lang"], "category": row["category"],
                      "wer": wer, "hits": len(hits), "phrases": len(row["phrases"]), "text": row["text"], "heard": written}
            results.append(result)
            if args.verbose and (wer > 0 or len(hits) < len(row["phrases"])):
                print(json.dumps({"label": label, "id": row["id"], "wer": wer, "missed": [p for p in row["phrases"] if p not in hits],
                                  "text": row["text"], "written": written, "expected": row["spoken"][0] if row["spoken"] else None},
                                 ensure_ascii=False))
    report(results, labels, by_category=not args.brief)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)

    p = sub.add_parser("export", help="the sentences as JSON lines")
    p.add_argument("--lang", default="en,fr")
    p.add_argument("--sentences", action="append", default=[])
    p.set_defaults(run=cmd_export)

    p = sub.add_parser("speak", help="speak the sentences into WAV files (TTS_API_KEY for the key)")
    p.add_argument("--url", default="http://localhost:8000")
    p.add_argument("--label", required=True, help="the server's name in the results, e.g. its version")
    p.add_argument("--model", default="english")
    p.add_argument("--voice", required=True)
    p.add_argument("--lang", default="en")
    p.add_argument("--out", required=True)
    p.add_argument("--sentences", action="append", default=[])
    p.add_argument("--limit", type=int, default=0)
    p.add_argument("--match", default="", help="only the sentences whose id or kind this regex finds")
    p.add_argument("--pause", type=float, default=0, help="seconds between requests, to spare the server")
    p.set_defaults(run=cmd_speak)

    p = sub.add_parser("score", help="transcribe the WAV files with Whisper and score them")
    p.add_argument("--out", required=True)
    p.add_argument("--labels", required=True, help="one label, or two to compare: old,new")
    p.add_argument("--voice", required=True, help="one voice or several, comma-separated")
    p.add_argument("--lang", default="en")
    p.add_argument("--sentences", action="append", default=[])
    p.add_argument("--match", default="")
    p.add_argument("--whisper", default="small")
    p.add_argument("--threads", type=int, default=4)
    p.add_argument("--save", default="", help="also write each scored sentence to this JSON lines file")
    p.set_defaults(run=cmd_score)

    p = sub.add_parser("text", help="score what the normalizer writes, from its WebAssembly package")
    p.add_argument("--wasm", action="append", required=True, help="a package directory; twice to compare: old, then new")
    p.add_argument("--lang", default="en,fr,de,es,it,pt,nl,sw")
    p.add_argument("--sentences", action="append", default=[])
    p.add_argument("--verbose", action="store_true", help="also print each sentence that is not read as expected")
    p.add_argument("--brief", action="store_true", help="no summary by kind of text")
    p.set_defaults(run=cmd_text)

    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
