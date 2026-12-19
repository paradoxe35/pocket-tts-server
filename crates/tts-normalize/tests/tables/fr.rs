use super::{check, keeps_sentences, unchanged};

#[test]
fn numbers_dates_times_amounts() {
    check(
        "fr",
        &[
            (
                "Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %.",
                "Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente, mille personnes, soit deux virgule cinq pour cent.",
            ),
            (
                "Le 1er mai, il a payé 45 € pour 3 livres.",
                "Le premier mai, il a payé quarante-cinq euros pour trois livres.",
            ),
            ("le 1 mai", "le premier mai"),
            (
                "Le train part à 18:45 et arrive à 21h.",
                "Le train part à dix-huit heures quarante-cinq et arrive à vingt et une heures.",
            ),
            ("à 1h", "à une heure"),
            ("à 12 h 05", "à douze heures cinq"),
            ("de 9h-17h", "de neuf heures à dix-sept heures"),
            (
                "Elle a fini 2e sur 150 coureurs, avec 3,75 secondes d'avance.",
                "Elle a fini deuxième sur cent cinquante coureurs, avec trois virgule soixante-quinze secondes d'avance.",
            ),
            (
                "La facture de 1 250,50 $ est due le 15/03/2024.",
                "La facture de mille deux cent cinquante dollars cinquante est due le quinze mars deux mille vingt-quatre.",
            ),
            ("le 01/05/2024", "le premier mai deux mille vingt-quatre"),
            ("10 000 FCFA", "dix mille francs CFA"),
            ("1 000 000 €", "un million d'euros"),
            ("1 £", "une livre"),
            ("3,05", "trois virgule zéro cinq"),
            ("-5 °C", "moins cinq degrés Celsius"),
            ("1 000,5", "mille virgule cinq"),
        ],
    );
}

#[test]
fn cardinals() {
    check(
        "fr",
        &[
            ("0", "zéro"),
            ("1", "un"),
            ("16", "seize"),
            ("17", "dix-sept"),
            ("21", "vingt et un"),
            ("22", "vingt-deux"),
            ("31", "trente et un"),
            ("70", "soixante-dix"),
            ("71", "soixante et onze"),
            ("72", "soixante-douze"),
            ("80", "quatre-vingts"),
            ("81", "quatre-vingt-un"),
            ("90", "quatre-vingt-dix"),
            ("91", "quatre-vingt-onze"),
            ("99", "quatre-vingt-dix-neuf"),
            ("100", "cent"),
            ("101", "cent un"),
            ("200", "deux cents"),
            ("201", "deux cent un"),
            ("280", "deux cent quatre-vingts"),
            ("1001", "mille un"),
            ("2000", "deux mille"),
            ("80 000", "quatre-vingt mille"),
            ("200 000", "deux cent mille"),
            ("21 000", "vingt et un mille"),
            ("1 000 000", "un million"),
            ("2 000 000", "deux millions"),
            ("80 000 000", "quatre-vingts millions"),
            ("2 000 000 000", "deux milliards"),
            (
                "1 234 567",
                "un million deux cent trente-quatre mille cinq cent soixante-sept",
            ),
            ("12345", "douze mille trois cent quarante-cinq"),
            ("-5", "moins cinq"),
            ("−5", "moins cinq"),
        ],
    );
}

#[test]
fn thousands_and_decimals() {
    check(
        "fr",
        &[
            ("1 000", "mille"),
            ("1\u{a0}000", "mille"),
            ("1\u{202f}000", "mille"),
            ("1\u{a0}000 000", "un million"),
            ("1\u{202f}000\u{202f}000", "un million"),
            ("10.000", "dix mille"),
            ("10 000 habitants", "dix mille habitants"),
            ("100 000", "cent mille"),
            ("2,5", "deux virgule cinq"),
            ("0,5", "zéro virgule cinq"),
            ("3,05", "trois virgule zéro cinq"),
            ("3,14159", "trois virgule un quatre un cinq neuf"),
            ("1 000,25", "mille virgule vingt-cinq"),
        ],
    );
    unchanged("fr", &["1.5", "3.14"]);
}

#[test]
fn numbers_agree_with_a_feminine_noun() {
    check(
        "fr",
        &[
            ("1 heure", "une heure"),
            ("à 21 heures", "à vingt et une heures"),
            ("21 personnes", "vingt et une personnes"),
            ("31 Femmes", "trente et une Femmes"),
            ("81 pages", "quatre-vingt-une pages"),
            ("101 fois", "cent une fois"),
            ("1001 nuits", "mille une nuits"),
            ("1 semaine", "une semaine"),
            ("21 voix", "vingt et une voix"),
            ("71 personnes", "soixante et onze personnes"),
            ("3 heures", "trois heures"),
            ("21 000 personnes", "vingt et un mille personnes"),
            ("21 livres", "vingt et un livres"),
            ("21 hommes", "vingt et un hommes"),
            ("21 ans", "vingt et un ans"),
            ("21, personnes", "vingt et un, personnes"),
            ("à 21h", "à vingt et une heures"),
            ("à 1h01", "à une heure une"),
            ("21h21", "vingt et une heures vingt et une"),
            ("0h15", "zéro heure quinze"),
            ("21 £", "vingt et une livres"),
            ("1 €", "un euro"),
            ("21 €", "vingt et un euros"),
        ],
    );
}

#[test]
fn ordinals() {
    check(
        "fr",
        &[
            ("1er", "premier"),
            ("1ᵉʳ", "premier"),
            ("1re", "première"),
            ("1ʳᵉ", "première"),
            ("1ère", "première"),
            ("1ers", "premiers"),
            ("1ᵉʳˢ", "premiers"),
            ("1res", "premières"),
            ("1ères", "premières"),
            ("2e", "deuxième"),
            ("2ᵉ", "deuxième"),
            ("2ème", "deuxième"),
            ("2eme", "deuxième"),
            ("2es", "deuxièmes"),
            ("3èmes", "troisièmes"),
            ("2nd", "second"),
            ("2nde", "seconde"),
            ("2d", "second"),
            ("2de", "seconde"),
            ("2ndes", "secondes"),
            ("21e", "vingt et unième"),
            ("100e", "centième"),
            ("le 3e jour", "le troisième jour"),
            ("(2e)", "(deuxième)"),
        ],
    );
    unchanged(
        "fr",
        &[
            "1e", "2er", "2re", "3nd", "3d", "1de", "2des", "1er-2e", "2e-3e",
        ],
    );
}

#[test]
fn ordinals_and_roman_numerals() {
    check(
        "fr",
        &[
            ("1re", "première"),
            ("1ère", "première"),
            ("2nde", "seconde"),
            ("3ème", "troisième"),
            ("1ᵉʳ", "premier"),
            ("XXe siècle", "vingtième siècle"),
            ("IIe siècle", "deuxième siècle"),
            ("Louis Ier", "Louis premier"),
            ("Ve République", "cinquième République"),
            ("Louis XIV", "Louis quatorze"),
            ("Jean-Paul II", "Jean-Paul deux"),
            ("chapitre III", "chapitre trois"),
            ("le XIX siècle", "le dix-neuvième siècle"),
        ],
    );
    unchanged(
        "fr",
        &[
            "Le chat",
            "Ce matin",
            "Clé",
            "Lire",
            "1er-2e",
            "I",
            "V",
            "Malcolm X",
            "Article L. 12a",
        ],
    );
}

#[test]
fn roman_numerals_in_context() {
    check(
        "fr",
        &[
            ("XIXe siècle", "dix-neuvième siècle"),
            ("XXIe siècle", "vingt et unième siècle"),
            ("XIXe et XXe siècles", "dix-neuvième et vingtième siècles"),
            ("Ire République", "première République"),
            ("IIIe République", "troisième République"),
            ("François Ier", "François premier"),
            ("Henri IV", "Henri quatre"),
            ("Napoléon III", "Napoléon trois"),
            ("Pie XII", "Pie douze"),
            ("Benoît XVI", "Benoît seize"),
            ("Elizabeth II", "Elizabeth deux"),
            ("Charles V", "Charles cinq"),
            ("Louis X", "Louis dix"),
            ("Pie X", "Pie dix"),
            ("Charles VI.", "Charles six."),
            ("(Louis XIV)", "(Louis quatorze)"),
            ("Vatican II", "Vatican deux"),
            ("tome II", "tome deux"),
            ("Tome II", "Tome deux"),
            ("acte V", "acte cinq"),
            ("psaume XXIII", "psaume vingt-trois"),
            ("l'an II", "l'an deux"),
        ],
    );
    unchanged(
        "fr",
        &[
            "Le XX",
            "Le XV de France",
            "En IV",
            "Taille XL",
            "Mon CV",
            "XL",
            "Il",
            "Ici",
            "Vive la France",
            "VIC",
            "MIX",
            "Pierre I",
            "Elle a dit V",
            "Les Misérables",
            "Louis XL",
            "Henri IIII",
        ],
    );
}

#[test]
fn percent_and_currencies() {
    check(
        "fr",
        &[
            ("50 %", "cinquante pour cent"),
            ("50%", "cinquante pour cent"),
            ("50\u{a0}%", "cinquante pour cent"),
            ("12,5 %", "douze virgule cinq pour cent"),
            ("10-20 %", "dix à vingt pour cent"),
            ("45 €", "quarante-cinq euros"),
            ("45,50 €", "quarante-cinq euros cinquante"),
            ("1,50 €", "un euro cinquante"),
            ("0 €", "zéro euro"),
            ("0,50 €", "cinquante centimes"),
            ("0,01 €", "un centime"),
            ("0,99 $", "quatre-vingt-dix-neuf cents"),
            ("€45", "quarante-cinq euros"),
            ("€ 45", "quarante-cinq euros"),
            ("$5", "cinq dollars"),
            ("5 $", "cinq dollars"),
            ("1 000 FCFA", "mille francs CFA"),
            ("5000 F CFA", "cinq mille francs CFA"),
            ("1 FCFA", "un franc CFA"),
            ("500 XOF", "cinq cents francs CFA"),
            ("20 EUR", "vingt euros"),
            ("1 000 000 $", "un million de dollars"),
            ("2 000 000 €", "deux millions d'euros"),
            ("3 000 000 000 FCFA", "trois milliards de francs CFA"),
        ],
    );
}

#[test]
fn times() {
    check(
        "fr",
        &[
            ("12h30", "douze heures trente"),
            ("12 h 30", "douze heures trente"),
            ("8h", "huit heures"),
            ("8h00", "huit heures"),
            ("à 12h", "à douze heures"),
            ("à 0h", "à zéro heure"),
            ("18:45", "dix-huit heures quarante-cinq"),
            ("Vers 18:45", "Vers dix-huit heures quarante-cinq"),
            ("à 24:00", "à vingt-quatre heures"),
            ("de 9h à 17h30", "de neuf heures à dix-sept heures trente"),
            ("9:00-17:00", "neuf heures à dix-sept heures"),
        ],
    );
    unchanged("fr", &["25:00", "12h60", "12h5", "24h/24", "midi"]);
}

#[test]
fn dates_and_years() {
    check(
        "fr",
        &[
            (
                "25 juillet 1965",
                "vingt-cinq juillet mille neuf cent soixante-cinq",
            ),
            ("1er janvier", "premier janvier"),
            ("le 1er janvier 2000", "le premier janvier deux mille"),
            (
                "25/07/1965",
                "vingt-cinq juillet mille neuf cent soixante-cinq",
            ),
            (
                "25.07.1965",
                "vingt-cinq juillet mille neuf cent soixante-cinq",
            ),
            (
                "31/12/1999",
                "trente et un décembre mille neuf cent quatre-vingt-dix-neuf",
            ),
            ("2024-03-15", "quinze mars deux mille vingt-quatre"),
            ("en 1965", "en mille neuf cent soixante-cinq"),
            ("en 2024", "en deux mille vingt-quatre"),
            ("l'an 1000", "l'an mille"),
            ("du 1 au 3 mai", "du un au trois mai"),
        ],
    );
    unchanged(
        "fr",
        &["07/25/1965", "13/13/2024", "25/07/65", "1er-31 mai"],
    );
}

#[test]
fn ranges_and_references() {
    check(
        "fr",
        &[
            ("1-20", "un à vingt"),
            ("Pages 1–20.", "Pages un à vingt."),
            ("pages 10-12", "pages dix à douze"),
            (
                "1965-1970",
                "mille neuf cent soixante-cinq à mille neuf cent soixante-dix",
            ),
            (
                "en 1914-1918.",
                "en mille neuf cent quatorze à mille neuf cent dix-huit.",
            ),
            ("Jean 3:16", "Jean trois, seize"),
            ("Jean 3:16.", "Jean trois, seize."),
            ("Jean 3:16-18", "Jean trois, seize à dix-huit"),
            ("Genèse 1:1", "Genèse un, un"),
            ("Apocalypse 22:21", "Apocalypse vingt-deux, vingt et un"),
            ("cf. Jean 3:16", "confer Jean trois, seize"),
            ("Apocalypse 1.1-20", "Apocalypse un, un à vingt"),
            ("Matthieu 5.3", "Matthieu cinq, trois"),
            ("Jean 3.16.", "Jean trois, seize."),
            ("Ésaïe 53.5", "Ésaïe cinquante-trois, cinq"),
            ("Ps 23.1", "Psaume vingt-trois, un"),
            ("1 Jean 1.9", "première Jean un, neuf"),
            ("Jean 3.16a", "Jean trois, seize"),
        ],
    );
    unchanged(
        "fr",
        &[
            "20-1",
            "01-20",
            "Jean 3.16.2",
            "jean 3.16",
            "Windows 3.1",
            "Python 3.12",
        ],
    );
}

#[test]
fn units_degrees_fractions() {
    check(
        "fr",
        &[
            ("5 km", "cinq kilomètres"),
            ("1 km", "un kilomètre"),
            ("0 km", "zéro kilomètre"),
            ("21 km", "vingt et un kilomètres"),
            ("1,5 km", "un virgule cinq kilomètre"),
            ("2,5 km", "deux virgule cinq kilomètres"),
            ("1 000 000 km", "un million de kilomètres"),
            ("100 km/h", "cent kilomètres par heure"),
            ("5 m²", "cinq mètres carrés"),
            ("20 km²", "vingt kilomètres carrés"),
            ("30 mg", "trente milligrammes"),
            ("1 ml", "un millilitre"),
            ("1 l", "un litre"),
            ("2 l", "deux litres"),
            ("1 m", "un mètre"),
            ("20 °C", "vingt degrés Celsius"),
            ("1 °C", "un degré Celsius"),
            ("0 °C", "zéro degré Celsius"),
            ("0,5 °C", "zéro virgule cinq degré Celsius"),
            ("-1 °C", "moins un degré Celsius"),
            ("-10 °C", "moins dix degrés Celsius"),
            ("98 °F", "quatre-vingt-dix-huit degrés Fahrenheit"),
            ("20°", "vingt degrés"),
            ("1/2", "un demi"),
            ("1/3", "un tiers"),
            ("2/3", "deux tiers"),
            ("1/4", "un quart"),
            ("3/4", "trois quarts"),
            ("½", "un demi"),
            ("¾", "trois quarts"),
        ],
    );
    check("fr", &[("10m", "dix mètres"), ("5 kmh", "cinq kmh")]);
    unchanged("fr", &["2/5", "10mm2", "km"]);
}

#[test]
fn references_ranges_phones_symbols() {
    check(
        "fr",
        &[
            (
                "Lisez Jean 3:16 et les versets 1-20 du chapitre 5.",
                "Lisez Jean trois, seize et les versets un à vingt du chapitre cinq.",
            ),
            (
                "Appelez le 06 12 34 56 78",
                "Appelez le zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "+33 6 12 34 56 78",
                "plus trente-trois, six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "06.12.34.56.78",
                "zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "06-12-34-56-78",
                "zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "01 23 45 67 89",
                "zéro un, vingt-trois, quarante-cinq, soixante-sept, quatre-vingt-neuf",
            ),
            ("§ 53-55", "paragraphes cinquante-trois à cinquante-cinq"),
            ("50 km/h", "cinquante kilomètres par heure"),
            ("1/2", "un demi"),
            ("et/ou", "et ou"),
            ("A & B", "A et B"),
            ("2 + 2 = 4", "deux plus deux égale quatre"),
            ("#1", "numéro un"),
            ("~50", "environ cinquante"),
            ("2,5 km", "deux virgule cinq kilomètres"),
        ],
    );
}

#[test]
fn symbols() {
    check(
        "fr",
        &[
            ("§ 12", "paragraphe douze"),
            ("§12", "paragraphe douze"),
            ("§§ 12-14", "paragraphes douze à quatorze"),
            ("Pierre & Marie", "Pierre et Marie"),
            ("lui et/ou elle", "lui et ou elle"),
            ("2 + 3 = 5", "deux plus trois égale cinq"),
            ("n° 5", "numéro cinq"),
            ("N° 12", "numéro douze"),
            ("nº 3", "numéro trois"),
            ("≈ 20", "environ vingt"),
        ],
    );
    unchanged(
        "fr",
        &["a&b", "R&D", "C++", "a+b", "x+1", "km/h", "§", "#include"],
    );
}

#[test]
fn abbreviations() {
    check(
        "fr",
        &[
            (
                "M. Dupont habite au n° 12",
                "Monsieur Dupont habite au numéro douze",
            ),
            ("Bonjour M. Dupont", "Bonjour Monsieur Dupont"),
            ("n°12", "numéro douze"),
            (
                "Mme Curie, Mlle Roy, Dr Martin",
                "Madame Curie, Mademoiselle Roy, Docteur Martin",
            ),
            ("MM. Dupont", "Messieurs Dupont"),
            ("St-Denis, Ste Anne", "Saint-Denis, Sainte Anne"),
            (
                "en 52 av. J.-C. Puis",
                "en cinquante-deux avant Jésus-Christ. Puis",
            ),
            ("pommes, etc. Ensuite", "pommes, et cetera. Ensuite"),
            ("c.-à-d. ceci", "c'est-à-dire ceci"),
        ],
    );
    unchanged("fr", &["J. M. Dupont", "M. et", "Mmex"]);
}

#[test]
fn more_abbreviations() {
    check(
        "fr",
        &[
            ("M. et Mme Dupont", "Monsieur et Madame Dupont"),
            ("Mmes Dupont", "Mesdames Dupont"),
            ("Mlles Roy", "Mesdemoiselles Roy"),
            ("Dr. Martin", "Docteur Martin"),
            ("Pr Martin", "Professeur Martin"),
            ("Pr. Martin", "Professeur Martin"),
            ("Me Dupont", "Maître Dupont"),
            ("Mgr Lustiger", "Monseigneur Lustiger"),
            ("St. Pierre", "Saint Pierre"),
            ("Ste-Foy", "Sainte-Foy"),
            (
                "en 300 av. J.-C., puis",
                "en trois cents avant Jésus-Christ, puis",
            ),
            ("en 70 apr. J.-C.", "en soixante-dix après Jésus-Christ."),
            (
                "en 70 ap. J.-C. et",
                "en soixante-dix après Jésus-Christ et",
            ),
            ("J.-C. a dit", "Jésus-Christ a dit"),
            ("cf. p. 12", "confer page douze"),
            ("Cf. chapitre 2", "confer chapitre deux"),
            ("pp. 12-14", "pages douze à quatorze"),
            ("vol. 2", "volume deux"),
            ("t. 2", "tome deux"),
            ("chap. 3", "chapitre trois"),
            ("art. 12", "article douze"),
            ("fig. 4", "figure quatre"),
            ("env. 50", "environ cinquante"),
            ("p. ex. ceci", "par exemple ceci"),
            ("N.B. lire", "nota bene lire"),
            ("Dupont & Cie.", "Dupont et Compagnie."),
            ("voir ibid.", "voir ibidem."),
            ("Venez, s.v.p.", "Venez, s'il vous plaît."),
        ],
    );
    unchanged(
        "fr",
        &[
            "Me voici",
            "P. Dupont",
            "Jésus-Christ",
            "St.",
            "t-shirt",
            "p.",
            "p",
            "Mgr.x",
            "Dr",
            "M. le maire",
            "Mesdames",
            "Prix",
        ],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "fr",
        &[
            "COVID-19",
            "x86_64",
            "3D",
            "4K",
            "192.168.1.1",
            "USA",
            "ONU",
            "a+b",
            "f(42)",
            "http://a.b/c?x=1",
            "1.2.3",
            "A4",
            "MP3",
            "H2O",
            "CO2",
            "B12",
            "5G",
            "0x1F",
            "1e10",
            "tab[3]",
            "Paris, Lyon et Marseille",
            "La France",
            "Le Monde",
            "Bonjour à tous !",
        ],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "fr",
        &[
            "Il a payé 3,50 €. Puis 2,5 % de plus. Fin.",
            "Né en 1965. Mort en 2024 !",
            "À 12h30. Lisez Jean 3:16. Pages 1-20.",
            "Des pommes, etc. Puis des poires.",
            "Voir le XIXe siècle. Fin.",
            "Il est 1er. Elle est 2e. Louis XIV. Fin.",
            "Lisez Jean 3.16. Puis Apocalypse 1.1-20.",
            "Venez, s.v.p. Merci.",
        ],
    );
}

#[test]
fn a_capitalized_word_before_a_time() {
    check("fr", &[("Réunion 9:00", "Réunion neuf heures")]);
}

#[test]
fn sentences_in_capitals() {
    check(
        "fr",
        &[
            ("JÉSUS EST LE SEIGNEUR.", "Jésus est le seigneur."),
            (
                "AVIS AUX LOCATAIRES : L'EAU SERA COUPÉE LE 12 MAI DE 9H À 12H30.",
                "Avis aux locataires : l'eau sera coupée le douze mai de neuf heures à douze heures trente.",
            ),
            (
                "DÉFENSE DE FUMER. ACCÈS INTERDIT AU PUBLIC !",
                "Défense de fumer. Accès interdit au public !",
            ),
            (
                "URGENT : MERCI DE RÉPONDRE AVANT VENDREDI.",
                "Urgent : merci de répondre avant vendredi.",
            ),
            (
                "TITRE PREMIER\nDISPOSITIONS GÉNÉRALES\nArticle 1. Le présent code s'applique.",
                "Titre premier\nDispositions générales\nArticle un. Le présent code s'applique.",
            ),
            (
                "Il a dit : JE NE VEUX PAS PARTIR.",
                "Il a dit : je ne veux pas partir.",
            ),
            ("« AU SECOURS ! » cria-t-il.", "« Au secours ! » cria-t-il."),
            ("(ENTRÉE GRATUITE)", "(Entrée gratuite)"),
            ("IL EST LÀ. JE T'AI VU.", "Il est là. Je t'ai vu."),
            ("IL Y A 3 HOMMES.", "Il y a trois hommes."),
            ("À BIENTÔT !", "À bientôt !"),
            (
                "JÉSUS EST LE SEIGNEUR de tous.",
                "Jésus est le seigneur de tous.",
            ),
            ("L'ÉTERNEL EST MON BERGER.", "L'éternel est mon berger."),
            (
                "J. R. R. TOLKIEN A ÉCRIT CE LIVRE.",
                "J. R. R. Tolkien a écrit ce livre.",
            ),
            ("M. DUPONT EST ARRIVÉ.", "Monsieur Dupont est arrivé."),
            (
                "MME DUPONT ET M. MARTIN",
                "Madame Dupont et Monsieur Martin",
            ),
            (
                "LISEZ JEAN 3:16 CE SOIR.",
                "Lisez Jean trois, seize ce soir.",
            ),
            (
                "LE 1ER MAI, 10 KM ET 5KG. FILM EN 3D ET 4G.",
                "Le premier mai, dix kilomètres et cinq kilogrammes. Film en 3D et 4G.",
            ),
            ("PRIX : 10 000 FCFA.", "Prix : dix mille francs CFA."),
            (
                "LE COVID-19 ET LE MP3 SONT LÀ.",
                "Le COVID-19 et le MP3 sont là.",
            ),
            (
                "LE PDG DE LA SNCF A DÉMISSIONNÉ.",
                "Le PDG de la SNCF a démissionné.",
            ),
            ("Jésus EST LE SEIGNEUR.", "Jésus est le seigneur."),
            ("LA VIE EST BELLE.", "La vie est belle."),
            ("IL FAUT LIRE ET LIER.", "Il faut lire et lier."),
            (
                "C'EST LE PLAN B. ENSUITE ON VERRA.",
                "C'est le plan B. Ensuite on verra.",
            ),
            ("IL A DIT OUI À A.", "Il a dit oui à a."),
        ],
    );
}

#[test]
fn words_in_capitals_in_a_sentence() {
    check(
        "fr",
        &[
            ("le SEIGNEUR vivant", "le Seigneur vivant"),
            ("SEIGNEUR, aie pitié.", "Seigneur, aie pitié."),
            ("CIVIL", "Civil"),
            ("LIVRE", "Livre"),
            ("JÉSUS-CHRIST est venu.", "Jésus-Christ est venu."),
            ("Gloire à L'ÉTERNEL !", "Gloire à l'Éternel !"),
            ("L'ÉTERNEL est mon berger.", "L'Éternel est mon berger."),
            (
                "la gloire de L'ÉTERNEL DES ARMÉES",
                "la gloire de l'éternel des armées",
            ),
            ("le SEIGNEUR DIEU a parlé", "le seigneur Dieu a parlé"),
            ("C'est VRAIMENT important.", "C'est Vraiment important."),
            ("Réunion ANNULÉE demain.", "Réunion Annulée demain."),
            (
                "le siège de l'UNESCO à Paris",
                "le siège de l'Unesco à Paris",
            ),
            (
                "il est LE ROI DES NATIONS et le prince",
                "il est le roi des nations et le prince",
            ),
            ("au XIXE siècle", "au dix-neuvième siècle"),
            ("le 1 MAI", "le premier mai"),
            ("il faut LIRE", "il faut lire"),
            ("le DIEU vivant", "le Dieu vivant"),
            ("DIEU est amour.", "Dieu est amour."),
        ],
    );
    unchanged(
        "fr",
        &[
            "L'ONU et les USA, l'ADN, le FBI, la SNCF.",
            "Le fichier MP3 et les PDFs de l'iPhone chez McDonald.",
            "J. R. R. Tolkien et la page A.",
            "Il a vu la CIA ET LE FBI.",
            "Le 4G et le 5G, la RTL et le HTML.",
            "le XIXE arrondissement",
            "selon la NASA",
            "Henri IIII",
            "ሰላም",
        ],
    );
}

#[test]
fn roman_numerals_in_capitals() {
    check(
        "fr",
        &[
            ("CHAPITRE III", "Chapitre trois"),
            ("LE TOME II EST SORTI.", "Le tome deux est sorti."),
            (
                "LE ROI LOUIS XIV EST NÉ AU XVIIE SIÈCLE.",
                "Le roi Louis quatorze est né au dix-septième siècle.",
            ),
            (
                "LE PAPE JEAN-PAUL II EST VENU.",
                "Le pape Jean-Paul deux est venu.",
            ),
            ("CHARLES VI EST MORT.", "Charles six est mort."),
            ("le roi LOUIS XIV est né", "le roi Louis quatorze est né"),
            (
                "Louis XIV et chapitre III",
                "Louis quatorze et chapitre trois",
            ),
            ("XIXe siècle", "dix-neuvième siècle"),
            ("LA VIE AU XXE SIÈCLE.", "La vie au vingtième siècle."),
            (
                "IL EST NÉ EN 1638.",
                "Il est né en mille six cent trente-huit.",
            ),
        ],
    );
}

#[test]
fn numerals_and_titles_in_sentences_in_capitals() {
    check(
        "fr",
        &[
            ("LE DR. MARTIN EST LÀ.", "Le Docteur Martin est là."),
            (
                "LA IIIE RÉPUBLIQUE EST NÉE.",
                "La troisième république est née.",
            ),
            ("FRANÇOIS IER EST ROI.", "François premier est roi."),
            (
                "NAPOLÉON IER ET LOUIS XIV.",
                "Napoléon premier et Louis quatorze.",
            ),
            ("Le XXE SIÈCLE fut long.", "Le vingtième siècle fut long."),
            ("François IER est roi.", "François premier est roi."),
            ("LA PAGE XII EST BLANCHE.", "La Page XII est blanche."),
        ],
    );
}

#[test]
fn short_sentences_and_acronyms_in_capitals() {
    check(
        "fr",
        &[
            ("NON MERCI.", "Non merci."),
            ("IL EST LÀ.", "Il est là."),
            ("C'EST FINI.", "C'est fini."),
            ("Il faut LIRE ce LIVRE.", "Il faut lire ce Livre."),
        ],
    );
    unchanged(
        "fr",
        &["ADN, ARN ET VIH.", "L'OTAN rencontre l'UE.", "OUI."],
    );
}

#[test]
fn words_that_look_like_numerals_with_a_suffix() {
    check(
        "fr",
        &[
            ("UN VER DE TERRE EST LÀ.", "Un ver de terre est là."),
            ("IL ÉTAIT IVRE MORT.", "Il était ivre mort."),
            ("Il était IVRE mort.", "Il était ivre mort."),
            (
                "SA COLÈRE, SON IRE, ÉTAIT GRANDE.",
                "Sa colère, son ire, était grande.",
            ),
            (
                "LE TRAIN PART À 3:15",
                "Le train part à trois heures quinze",
            ),
        ],
    );
    unchanged("fr", &["Sa colère, son IRE, était grande."]);
}

#[test]
fn numerals_with_a_suffix_before_a_word_in_capitals() {
    check(
        "fr",
        &[
            (
                "LA IIE GUERRE MONDIALE A DURÉ SIX ANS.",
                "La deuxième guerre mondiale a duré six ans.",
            ),
            (
                "LA VE RÉPUBLIQUE EST NÉE EN 1958.",
                "La cinquième république est née en mille neuf cent cinquante-huit.",
            ),
            (
                "LE IER CONSUL ÉTAIT BONAPARTE.",
                "Le premier consul était bonaparte.",
            ),
            (
                "LA XE ÉDITION DU FESTIVAL.",
                "La dixième édition du festival.",
            ),
            (
                "LA IRE ÉDITION DU FESTIVAL.",
                "La première édition du festival.",
            ),
            ("SON IRE ÉTAIT GRANDE.", "Son première était grande."),
        ],
    );
}

#[test]
fn a_name_that_looks_like_a_numeral_with_a_suffix() {
    check(
        "fr",
        &[
            ("XIE JINPING EST VENU.", "Xie jinping est venu."),
            (
                "LE PRÉSIDENT XIE JINPING EST VENU.",
                "Le président xie jinping est venu.",
            ),
            ("M. XIE EST ARRIVÉ HIER.", "Monsieur Xie est arrivé hier."),
            (
                "LA XIE ÉDITION DU FESTIVAL.",
                "La onzième édition du festival.",
            ),
            (
                "LA FILLE DE XIE JINPING EST LÀ.",
                "La fille de onzième jinping est là.",
            ),
            ("LE SIÈCLE DES LUMIÈRES.", "Le siècle des lumières."),
        ],
    );
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "fr",
        &[
            (
                "“Ce ne sont pas la chair et le sang qui ont RÉVÉLÉ cela, MAIS MON PÈRE L’A RÉVÉLÉ, et SUR CETTE PIERRE (LA RÉVÉLATION) JE BÂTIRAI MON ÉGLISE” : L’Église est bâtie sur la Révélation.",
                "“Ce ne sont pas la chair et le sang qui ont Révélé cela, mais mon père l’a révélé, et sur cette pierre (la révélation) je bâtirai mon église” : L’Église est bâtie sur la Révélation.",
            ),
            (
                "Il nous a dit : VOUS DEVEZ ÊTRE PRÊTS AVANT MIDI, puis il est parti.",
                "Il nous a dit : vous devez être prêts avant midi, puis il est parti.",
            ),
            (
                "Et Jésus leur répondit : C'EST MOI QUI SUIS LE CHEMIN, et nul ne vient.",
                "Et Jésus leur répondit : c'est moi qui suis le chemin, et nul ne vient.",
            ),
            (
                "J'étais VRAIMENT FURIEUX quand j'ai vu la facture.",
                "J'étais vraiment furieux quand j'ai vu la facture.",
            ),
            (
                "MAIS MON PÈRE L'A RÉVÉLÉ, dit-il.",
                "Mais mon père l'a révélé, dit-il.",
            ),
            (
                "il est LE ROI DES ROIS et le prince",
                "il est le roi des rois et le prince",
            ),
            (
                "Quand il a insisté, je lui ai dit : JE NE VEUX PAS !",
                "Quand il a insisté, je lui ai dit : je ne veux pas !",
            ),
            (
                "Il a payé 10 000 FCFA HIER SOIR seulement.",
                "Il a payé dix mille francs CFA hier soir seulement.",
            ),
            (
                "Ce sont LES FORCES DE L'OTAN qui ont quitté la ville.",
                "Ce sont les forces de l'otan qui ont quitté la ville.",
            ),
            (
                "Il a répondu OUI MERCI et il est parti.",
                "Il a répondu oui merci et il est parti.",
            ),
            (
                "il a vu LE ROI LOUIS XIV ET LA SNCF hier",
                "il a vu le roi Louis quatorze et la SNCF hier",
            ),
            (
                "Appuyez sur OK OU ESC pour continuer.",
                "Appuyez sur OK ou ESC pour continuer.",
            ),
            (
                "Ils disent que L'UE ET L'ONU SONT là.",
                "Ils disent que l'UE et l'ONU sont là.",
            ),
            (
                "Appuyez sur ÉCHAP PUIS OK pour sortir.",
                "Appuyez sur échap puis OK pour sortir.",
            ),
            (
                "Il a dit : ÇA VA ICI, OÙ EST LÀ-BAS, ON A VU, et il est parti.",
                "Il a dit : ça va ici, où est là-bas, on a vu, et il est parti.",
            ),
            (
                "Il a dit : CA VA ETRE UN BEL ETE, et il est parti.",
                "Il a dit : ça va être un bel été, et il est parti.",
            ),
            (
                "Il a dit : ÇA VA ÊTRE UN BEL ÉTÉ, et il est parti.",
                "Il a dit : ça va être un bel été, et il est parti.",
            ),
            (
                "Il a dit : A MON AGE, L'AME ET L'ILE, et il est parti.",
                "Il a dit : a mon âge, l'âme et l'île, et il est parti.",
            ),
            (
                "Il a dit : À MON ÂGE, L'ÂME ET L'ÎLE, et il est parti.",
                "Il a dit : à mon âge, l'âme et l'île, et il est parti.",
            ),
        ],
    );
    unchanged("fr", &["Il a vu l'ONU, l'OTAN ET L'UE hier."]);
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "fr",
        &[
            (
                "Ce ne sont PAS trois personnes.",
                "Ce ne sont pas trois personnes.",
            ),
            ("Il est le SEUL Dieu.", "Il est le seul Dieu."),
            ("Il y a UN Dieu.", "Il y a un Dieu."),
            ("C'EST lui qui l'a dit.", "C'est lui qui l'a dit."),
            (
                "L'un produisait LA VIE, l'autre la mort.",
                "L'un produisait la vie, l'autre la mort.",
            ),
            ("NON, dit-il.", "Non, dit-il."),
            (
                "Lisez ACTES 2:38 ce soir.",
                "Lisez Actes deux, trente-huit ce soir.",
            ),
            ("C'est le 5 MAI à midi.", "C'est le cinq mai à midi."),
            ("Il a couru 10 KM hier.", "Il a couru dix KM hier."),
            (
                "Au CHAPITRE IV, LOUIS XIV lit II Timothée.",
                "Au chapitre quatre, Louis quatorze lit II Timothée.",
            ),
            ("IL Y A UN SEUL DIEU.", "Il y a un seul dieu."),
            ("Il y a UN 1 ici.", "Il y a un un ici."),
            ("Le SEIGNEUR DIEU a parlé.", "Le seigneur Dieu a parlé."),
        ],
    );
    unchanged("fr", &["L'UE, l'ONU et les USA, la touche ESC."]);
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "fr",
        &[
            (
                "l'Église ne pouvait PAS SUPPORTER les méchants.",
                "l'Église ne pouvait pas supporter les méchants.",
            ),
            (
                "Pas trois personnes, mais UNE SEULE personne.",
                "Pas trois personnes, mais une seule personne.",
            ),
        ],
    );
    unchanged("fr", &["Il a vu la CIA hier."]);
}

#[test]
fn acronyms_and_contractions_in_capitals() {
    check(
        "fr",
        &[
            ("mais c'était SA PROPRE foi.", "mais c'était sa propre foi."),
            (
                "et c'est CE MESSAGER-LÀ qui parle.",
                "et c'est ce messager-là qui parle.",
            ),
        ],
    );
    unchanged(
        "fr",
        &[
            "Renault SA a annoncé des pertes.",
            "Il porte la norme CE.",
            "L'UE et l'ONU sont là.",
        ],
    );
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "fr",
        &[
            (
                "comme le dit MAL. 4:6 dans la Bible.",
                "comme le dit Malachie quatre, six dans la Bible.",
            ),
            (
                "Lisez ROM. 8:3 ce soir.",
                "Lisez Romains huit, trois ce soir.",
            ),
            (
                "Il arrive À 10:30 demain.",
                "Il arrive À dix heures trente demain.",
            ),
            (
                "Lisez APOC. 22:5 ce soir.",
                "Lisez Apocalypse vingt-deux, cinq ce soir.",
            ),
            ("Le PSG 2:1 contre Lyon.", "Le PSG deux, un contre Lyon."),
            (
                "Il a pris la SNCF. 8:30 était l'heure.",
                "Il a pris la SNCF. huit heures trente était l'heure.",
            ),
        ],
    );
}

#[test]
fn short_sentences_of_common_words_in_capitals() {
    check(
        "fr",
        &[
            ("Il a demandé. NON. Jamais.", "Il a demandé. Non. Jamais."),
            (
                "Qui l'a fait ? LUI ! Bien sûr.",
                "Qui l'a fait ? Lui ! Bien sûr.",
            ),
        ],
    );
    unchanged("fr", &["Il a dit. OTAN. Rien de plus."]);
}

#[test]
fn bible_references() {
    check(
        "fr",
        &[
            ("I Jean 5:18", "première Jean cinq, dix-huit"),
            ("II Pierre 1:20", "deuxième Pierre un, vingt"),
            ("III Jean 1:4", "troisième Jean un, quatre"),
            (
                "1 Jean 5:18; 6:10",
                "première Jean cinq, dix-huit; six, dix",
            ),
            (
                "Lisez 1 Jean 5:18 ; 6:10 ce soir.",
                "Lisez première Jean cinq, dix-huit ; six, dix ce soir.",
            ),
            ("1Jn 5.18", "première Jean cinq, dix-huit"),
            ("2 Co 5:17", "deuxième Corinthiens cinq, dix-sept"),
            ("1re Pierre 2:9", "première Pierre deux, neuf"),
            (
                "Jn 3:16-18; 4:1",
                "Jean trois, seize à dix-huit; quatre, un",
            ),
            (
                "Rom. 8:28, 31, 35",
                "Romains huit, vingt-huit, trente et un, trente-cinq",
            ),
            ("Jean 3,16; 4,1", "Jean trois, seize; quatre, un"),
            ("Jean 3,16", "Jean trois virgule seize"),
            ("Jean 3:16a", "Jean trois, seize"),
            ("Jean 3:16b-18", "Jean trois, seize à dix-huit"),
            ("Genèse 1:6-7:10", "Genèse un, six à sept, dix"),
            ("Jean 3:16, 4:1", "Jean trois, seize, quatre, un"),
            ("Il est arrivé à 6:10.", "Il est arrivé à six heures dix."),
            (
                "Rendez-vous à 6:10; puis à 7:20.",
                "Rendez-vous à six heures dix; puis à sept heures vingt.",
            ),
            (
                "Il a payé 3,16 euros.",
                "Il a payé trois virgule seize euros.",
            ),
            ("Marc a 3,16 euros.", "Marc a trois virgule seize euros."),
            ("Il a lu 3 livres.", "Il a lu trois livres."),
        ],
    );
    unchanged("fr", &["I. Introduction", "Jean 3:16x", "1:6-7:10"]);
}

#[test]
fn numbers_and_times_by_a_book_name() {
    check(
        "fr",
        &[
            (
                "Lisez Jean 3,16. 18 personnes sont venues.",
                "Lisez Jean trois virgule seize. dix-huit personnes sont venues.",
            ),
            (
                "Notes : Jean 12,5 et Marc 14,5.",
                "Notes : Jean douze virgule cinq et Marc quatorze virgule cinq.",
            ),
            ("Es 3,14", "Es trois virgule quatorze"),
            ("Lisez Ex. 3,14", "Lisez Ex. trois virgule quatorze"),
            (
                "Il vit dans l'Est. 3,5 millions d'habitants.",
                "Il vit dans l'Est. trois virgule cinq millions d'habitants.",
            ),
            ("1. Jean 3:16", "un. Jean trois, seize"),
            (
                "II. Romains 8:28 : la suite",
                "II. Romains huit, vingt-huit : la suite",
            ),
            (
                "Jean 3:16, 99999999999999999999999",
                "Jean trois, seize, neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf neuf",
            ),
        ],
    );
}

#[test]
fn numbered_books_agree_with_the_book() {
    check(
        "fr",
        &[
            ("2 Pierre 1:20", "deuxième Pierre un, vingt"),
            ("1 Corinthiens 13:4", "première Corinthiens treize, quatre"),
            (
                "1 Thessaloniciens 4:16",
                "première Thessaloniciens quatre, seize",
            ),
            ("2 Timothée 3:16", "deuxième Timothée trois, seize"),
            ("1 Samuel 3:4", "premier Samuel trois, quatre"),
            ("2 Rois 2:11", "deuxième Rois deux, onze"),
            ("1 Chroniques 1:1", "premier Chroniques un, un"),
            ("1 Sm 3:4", "premier Samuel trois, quatre"),
            ("1er Jean 5:18", "premier Jean cinq, dix-huit"),
        ],
    );
}

#[test]
fn numbered_books_need_a_book() {
    check(
        "fr",
        &[
            ("le 1 Ma 9:30", "le un Ma neuf heures trente"),
            ("Groupe 1 Lu 9:30", "Groupe un Lu neuf heures trente"),
            ("1 Éz 3:16", "un Éz trois heures seize"),
            ("1 Co 13:4", "première Corinthiens treize, quatre"),
            ("1 Tm 3:16", "première Timothée trois, seize"),
            ("3 Jean 4", "troisième Jean quatre"),
        ],
    );
    check(
        "fr",
        &[
            ("Jean 3,16-18", "Jean trois, seize à dix-huit"),
            ("Romains 8,28-30", "Romains huit, vingt-huit à trente"),
        ],
    );
    check("fr", &[("Jean 3,16", "Jean trois virgule seize")]);
    unchanged("fr", &["Jean 1,7-2,3"]);
}

#[test]
fn one_chapter_books_before_a_word() {
    check("fr", &[("Il a 2 Jean 3 fois", "Il a deux Jean trois fois")]);
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "fr",
        &[
            (
                "25 déc. 2024",
                "vingt-cinq décembre deux mille vingt-quatre",
            ),
            ("25 déc 2024", "vingt-cinq décembre deux mille vingt-quatre"),
            ("lun. 6 janv.", "lundi six janvier."),
            ("Lun. 6 janv. Puis", "Lundi six janvier. Puis"),
            (
                "mer. 6 janv. 2025",
                "mercredi six janvier deux mille vingt-cinq",
            ),
            (
                "le 1er janv. 2024",
                "le premier janvier deux mille vingt-quatre",
            ),
            ("le 1 févr.", "le premier février."),
            ("5 sept. 2024", "cinq septembre deux mille vingt-quatre"),
            ("en sept 2024", "en septembre deux mille vingt-quatre"),
            ("du 3 au 5 avr., puis", "du trois au cinq avril, puis"),
            ("sam. 14 juil.", "samedi quatorze juillet."),
        ],
    );
    check(
        "fr",
        &[
            ("j'en ai 7 sept", "j'en ai sept sept"),
            ("la mer 6 fois", "la mer six fois"),
            ("12 sept", "douze sept"),
        ],
    );
    unchanged(
        "fr",
        &[
            "La mer est calme.",
            "sept ans",
            "Jeu de cartes.",
            "Sam est là.",
        ],
    );
}

#[test]
fn durations() {
    check(
        "fr",
        &[
            ("1 h 20 min", "une heure vingt minutes"),
            ("1h20min", "une heure vingt minutes"),
            ("10 h 30 min", "dix heures trente minutes"),
            ("2 h 5 min 30 s", "deux heures cinq minutes trente secondes"),
            ("1,5 s", "un virgule cinq seconde"),
            ("1 min 30 s", "une minute trente secondes"),
            ("90 min", "quatre-vingt-dix minutes"),
            ("1 min", "une minute"),
            ("21 min", "vingt et une minutes"),
            ("21 h", "vingt et une heures"),
            ("25 h", "vingt-cinq heures"),
            ("1,5 h", "un virgule cinq heure"),
            ("200 ms", "deux cents millisecondes"),
            ("1 ms", "une milliseconde"),
        ],
    );
    check(
        "fr",
        &[
            ("12h30", "douze heures trente"),
            ("2 h 30", "deux heures trente"),
            ("à 9h", "à neuf heures"),
        ],
    );
}

#[test]
fn more_units() {
    check(
        "fr",
        &[
            ("16 Go", "seize gigaoctets"),
            ("1 Go", "un gigaoctet"),
            ("512 Mo", "cinq cent douze mégaoctets"),
            ("64 Ko", "soixante-quatre kilooctets"),
            ("2 To", "deux téraoctets"),
            ("3,2 GHz", "trois virgule deux gigahertz"),
            ("100 MHz", "cent mégahertz"),
            ("33 cl", "trente-trois centilitres"),
            ("2 dl", "deux décilitres"),
            ("1 l", "un litre"),
            ("5 ml", "cinq millilitres"),
            ("3 Go!", "trois gigaoctets!"),
            ("8 GB", "huit gigaoctets"),
        ],
    );
    unchanged("fr", &["Go", "Mo et To."]);
}

/// The noun stays singular below two, a decimal too (Académie française, OQLF): "1,80 m", and
/// "1,5 million" as written.
#[test]
fn singular_below_two() {
    check(
        "fr",
        &[
            ("1,80 m", "un virgule quatre-vingts mètre"),
            ("0,5 l", "zéro virgule cinq litre"),
            ("2,5 m", "deux virgule cinq mètres"),
            ("1,5 million", "un virgule cinq million"),
            ("2,5 millions", "deux virgule cinq millions"),
            ("1,5 °C", "un virgule cinq degré Celsius"),
        ],
    );
}

#[test]
fn abbreviated_months_and_units_in_capitals() {
    check(
        "fr",
        &[
            (
                "LE 25 DÉC. 2024 À MIDI.",
                "Le vingt-cinq décembre deux mille vingt-quatre à midi.",
            ),
            (
                "IL A 16 GO DE MÉMOIRE.",
                "Il a seize gigaoctets de mémoire.",
            ),
        ],
    );
}

#[test]
fn a_weekday_after_a_sentence_end() {
    check(
        "fr",
        &[
            (
                "Il est venu. Lun. 6 janv.",
                "Il est venu. Lundi six janvier.",
            ),
            (
                "Il a attendu 5 min. puis il est parti.",
                "Il a attendu cinq minutes puis il est parti.",
            ),
        ],
    );
}

#[test]
fn a_sentence_after_a_day_and_month_or_a_unit() {
    check(
        "fr",
        &[
            (
                "Il est parti le 25 déc. 3 personnes sont restées.",
                "Il est parti le vingt-cinq déc. trois personnes sont restées.",
            ),
            (
                "Le 25 déc. il est revenu.",
                "Le vingt-cinq décembre il est revenu.",
            ),
            (
                "Il a couru 3 km. il est fatigué.",
                "Il a couru trois kilomètres. il est fatigué.",
            ),
            ("Il pèse 3 kg. ça va.", "Il pèse trois kilogrammes. ça va."),
        ],
    );
    keeps_sentences("fr", &["Il est parti le 25 déc. 3 personnes sont restées."]);
}

#[test]
fn durations_after_a_preposition() {
    check(
        "fr",
        &[
            (
                "Il roule depuis 2 h 30 min.",
                "Il roule depuis deux heures trente minutes.",
            ),
            (
                "Il a couru 1 h 20 min et 2 h 10 min.",
                "Il a couru une heure vingt minutes et deux heures dix minutes.",
            ),
            ("après 1 h 5 min", "après une heure cinq minutes"),
        ],
    );
}

#[test]
fn amounts_with_a_scale_symbol_a_code_or_cents() {
    check(
        "fr",
        &[
            (
                "Un budget de 1,2 M€.",
                "Un budget de un virgule deux million d'euros.",
            ),
            ("1 M€", "un million d'euros"),
            ("21 M€", "vingt et un millions d'euros"),
            ("1,2 M €", "un virgule deux million d'euros"),
            ("3 Md$", "trois milliards de dollars"),
            ("3 Mds €", "trois milliards d'euros"),
            ("2,5 k€", "deux mille cinq cents euros"),
            ("1 k€", "mille euros"),
            ("5-10 M€", "cinq à dix millions d'euros"),
            ("EUR 100", "cent euros"),
            ("USD 1 000", "mille dollars"),
            ("1 000,50 $", "mille dollars cinquante"),
            ("1.50 $", "un dollar cinquante"),
        ],
    );
    check(
        "fr",
        &[
            ("1,2 M", "un virgule deux M"),
            ("20 M d'euros", "vingt M d'euros"),
        ],
    );
    unchanged("fr", &["M€", "k€", "Md$", "EUR", "EUR100"]);
    keeps_sentences("fr", &["Il a payé 1,2 M€. Puis 3 Md$. Fin."]);
}

#[test]
fn mixed_numbers_signs_and_multipliers() {
    check(
        "fr",
        &[
            ("2 1/2", "deux et demi"),
            ("3 1/4", "trois et un quart"),
            ("3 3/4", "trois et trois quarts"),
            ("2½", "deux et demi"),
            ("Il a 3 ans 1/2.", "Il a trois ans et demi."),
            ("1 an 1/2", "un an et demi"),
            ("2 heures 1/2", "deux heures et demie"),
            ("21 heures 1/2", "vingt et une heures et demie"),
            ("3 × 5", "trois sur cinq"),
            ("3 x 5", "trois sur cinq"),
            ("3 x 5 = 15", "trois fois cinq égale quinze"),
            (
                "une pièce de 4 x 5 m",
                "une pièce de quatre sur cinq mètres",
            ),
            ("10 - 3 = 7", "dix moins trois égale sept"),
            ("3 < 4", "trois inférieur à quatre"),
            ("3 > 2", "trois supérieur à deux"),
            ("3 ≤ 4", "trois inférieur ou égal à quatre"),
            ("3 ≥ 2", "trois supérieur ou égal à deux"),
            ("3 ≠ 4", "trois différent de quatre"),
            ("±5 %", "plus ou moins cinq pour cent"),
            ("5x", "cinq fois"),
            ("1x par jour", "une fois par jour"),
            ("21x", "vingt et une fois"),
            ("1,5x plus vite", "un virgule cinq fois plus vite"),
            ("×2", "fois deux"),
            ("ouvert 24/7", "ouvert vingt-quatre sur sept"),
            ("50/50", "cinquante-cinquante"),
        ],
    );
    check(
        "fr",
        &[
            ("le 3 mai 1/2", "le trois mai un demi"),
            ("Prenez 3 et 1/2.", "Prenez trois et un demi."),
            ("Les numéros 12 et 1/2.", "Les numéros douze et un demi."),
            ("Il a 3 kg 1/2.", "Il a trois kilogrammes et demi."),
            ("1 kg 1/2", "un kilogramme et demi"),
            ("2 h 1/2", "deux heures et demie"),
            ("3 Ans 1/2", "trois Ans un demi"),
            ("10 - 20 personnes", "dix - vingt personnes"),
            ("12h30 - 13h", "douze heures trente - treize heures"),
            ("Jean 3.16", "Jean trois, seize"),
        ],
    );
    unchanged(
        "fr",
        &[
            "Malcolm X",
            "x86",
            "x2",
            "4x4",
            ",5",
            "a ,5",
            "x = y",
            "a < b",
        ],
    );
    keeps_sentences("fr", &["Il a 3 ans 1/2. Puis 5x. Fin."]);
}

#[test]
fn scores_and_ratios() {
    check(
        "fr",
        &[
            ("gagné 3-1", "gagné trois à un"),
            ("une victoire 2-0", "une victoire deux à zéro"),
            ("perdu 1-2", "perdu un à deux"),
            ("format 16:9", "format seize sur neuf"),
            ("un rapport de 3:1", "un rapport de trois sur un"),
            ("Un rapport de 1:20", "Un rapport de un sur vingt"),
            ("À l'échelle 1:10", "À l'échelle un sur dix"),
            ("Il a gagné 21:19.", "Il a gagné vingt et un à dix-neuf."),
            (
                "Il a gagné 10:30 du matin.",
                "Il a gagné dix heures trente du matin.",
            ),
            (
                "Il a perdu 1:30 dans la montée.",
                "Il a perdu une heure trente dans la montée.",
            ),
        ],
    );
    check(
        "fr",
        &[
            ("à 16:30", "à seize heures trente"),
            ("de 16:30", "de seize heures trente"),
            ("Jean 3:16", "Jean trois, seize"),
        ],
    );
    unchanged("fr", &["16:9", "3-1", "une cote de 2:1"]);
}

#[test]
fn times_with_seconds() {
    check(
        "fr",
        &[
            (
                "À 1:30:45 nous partons.",
                "À une heure trente et quarante-cinq secondes nous partons.",
            ),
            ("à 13:30:00", "à treize heures trente"),
            (
                "Il a couru en 2:05:30.",
                "Il a couru en deux heures cinq minutes trente secondes.",
            ),
        ],
    );
    unchanged("fr", &["à 25:00:00", "12:61:00", "12:30:4"]);
}

#[test]
fn ranges_of_times() {
    check(
        "fr",
        &[
            ("Ouvert 9h-17h.", "Ouvert neuf heures à dix-sept heures."),
            ("de 9h à 17h", "de neuf heures à dix-sept heures"),
            ("midi-14h", "midi à quatorze heures"),
            ("minuit-6h", "minuit à six heures"),
            ("à 17:00 h", "à dix-sept heures"),
        ],
    );
    unchanged("fr", &["midi-3", "9am-5pm"]);
}

#[test]
fn months_with_years_quarters_and_decades() {
    check(
        "fr",
        &[
            ("T5 2024", "T5 deux mille vingt-quatre"),
            ("Q3 2024", "Q3 deux mille vingt-quatre"),
        ],
    );
    check(
        "fr",
        &[
            (
                "En 12/2024 nous partons.",
                "En décembre deux mille vingt-quatre nous partons.",
            ),
            (
                "Le 2024/12/25.",
                "Le vingt-cinq décembre deux mille vingt-quatre.",
            ),
            (
                "Au T3 2024, les ventes.",
                "Au troisième trimestre deux mille vingt-quatre, les ventes.",
            ),
            ("T1 2024", "Premier trimestre deux mille vingt-quatre"),
            ("Les années 60.", "Les années soixante."),
            (
                "De 1965-66 il travailla.",
                "De mille neuf cent soixante-cinq à mille neuf cent soixante-six il travailla.",
            ),
        ],
    );
    unchanged(
        "fr",
        &[
            "Le 25/12 nous partons.",
            "un T3 dans Paris",
            "1960s",
            "2010-11",
        ],
    );
}

#[test]
fn quarters_names_clock_times_and_ratios_in_context() {
    check(
        "fr",
        &[
            (
                "Un T3 2024 à louer.",
                "Un T3 deux mille vingt-quatre à louer.",
            ),
            (
                "Le 25/12/2024 13:30:45",
                "Le vingt-cinq décembre deux mille vingt-quatre treize heures trente et quarante-cinq secondes",
            ),
            (
                "durée 1:30:45",
                "durée une heure trente minutes quarante-cinq secondes",
            ),
        ],
    );
    unchanged("fr", &["engrais 10:10:10", "NPK 15:15:15"]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "fr",
        &[
            (
                "À 13:30:45 en France.",
                "À treize heures trente et quarante-cinq secondes en France.",
            ),
            (
                "à 13:30:45 après un retard",
                "à treize heures trente et quarante-cinq secondes après un retard",
            ),
        ],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "fr",
        &[
            ("20000 Ajaccio", "vingt mille Ajaccio"),
            (
                "Tél. : 0612345678",
                "Téléphone : zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            ("75001 Paris", "soixante-quinze zéro zéro un Paris"),
            (
                "12 rue de la Paix, 75002 Paris",
                "douze rue de la Paix, soixante-quinze zéro zéro deux Paris",
            ),
            (
                "01000 Bourg-en-Bresse",
                "zéro un zéro zéro zéro Bourg-en-Bresse",
            ),
            (
                "13100 Aix-en-Provence",
                "treize un zéro zéro Aix-en-Provence",
            ),
            (
                "code postal 75001",
                "code postal soixante-quinze zéro zéro un",
            ),
            ("CP 13001", "CP treize zéro zéro un"),
            ("n° 00123", "numéro zéro zéro un deux trois"),
            (
                "au numéro 13104 de la 125e Rue",
                "au numéro treize mille cent quatre de la cent vingt-cinquième Rue",
            ),
            ("cantique numéro 125", "cantique numéro cent vingt-cinq"),
            ("N° 12345", "numéro douze mille trois cent quarante-cinq"),
            ("n° 0123", "numéro zéro un deux trois"),
            ("n° 123456", "numéro un deux trois quatre cinq six"),
            (
                "commande n° 12345",
                "commande numéro un deux trois quatre cinq",
            ),
            (
                "Facture n° 12345",
                "Facture numéro un deux trois quatre cinq",
            ),
            ("#12345", "numéro un deux trois quatre cinq"),
            (
                "commande n° 12345678",
                "commande numéro un deux trois quatre cinq six sept huit",
            ),
            (
                "Compte 12345678",
                "Compte un deux trois quatre cinq six sept huit",
            ),
            (
                "réf. 2024-00123",
                "réf. deux zéro deux quatre, zéro zéro un deux trois",
            ),
            (
                "ISBN 978-2-07-036822-8",
                "ISBN neuf sept huit, deux, zéro sept, zéro trois six huit deux deux, huit",
            ),
            (
                "4111 1111 1111 1111",
                "quatre un un un, un un un un, un un un un, un un un un",
            ),
            (
                "FR76 3000 6000 0112 3456 7890 189",
                "FR sept six, trois zéro zéro zéro, six zéro zéro zéro, zéro un un deux, trois quatre cinq six, sept huit neuf zéro, un huit neuf",
            ),
            ("vol AF123", "vol AF un deux trois"),
            ("salle 4B", "salle quatre B"),
            ("porte B12", "porte B douze"),
            (
                "Tél. : 081 234 56 78",
                "Téléphone : zéro huit un, deux trois quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "Tél. 06 12 34 56 78",
                "Téléphone zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "06.12.34.56.78",
                "zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "tél. 0612345678",
                "téléphone zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "tél. 0612345678",
                "téléphone zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
            ),
            (
                "En 2024, 75001 Parisiens ont voté.",
                "En deux mille vingt-quatre, soixante-quinze mille un Parisiens ont voté.",
            ),
            ("Total, 20000 Euros.", "Total, vingt mille Euros."),
            ("Le vol 12 a eu lieu.", "Le vol douze a eu lieu."),
        ],
    );
    unchanged("fr", &["MP3 et COVID-19", "le vol AF", "2010-11"]);
    keeps_sentences(
        "fr",
        &["Téléphone : 06 12 34 56 78. Merci.", "75001 Paris. Merci."],
    );
}

#[test]
fn numbers_with_a_letter() {
    check(
        "fr",
        &[
            ("n° 132A", "numéro cent trente-deux A"),
            (
                "Pierre de construction spirituelle N°38A, tirée de",
                "Pierre de construction spirituelle numéro trente-huit A, tirée de",
            ),
            ("numéro 132A.", "numéro cent trente-deux A."),
            ("#12A", "numéro douze A"),
            ("n° 0132A", "numéro zéro un trois deux A"),
            ("page 12B", "page douze B"),
            ("p. 12B", "page douze B"),
            ("pp. 12A-13B", "pages douze A à treize B"),
            ("chapitre 3A", "chapitre trois A"),
            ("tome 2B", "tome deux B"),
            ("n° 101A/101B", "numéro cent un A et cent un B"),
            ("N° 12A, 12B et 13A", "numéro douze A, douze B et treize A"),
            ("n° 12A à 13B", "numéro douze A à treize B"),
            ("n° 12A ou 13B", "numéro douze A ou treize B"),
            ("n° 12A, 12B, et 12C", "numéro douze A, douze B, et douze C"),
            ("n° 12A,13B", "numéro douze A, treize B"),
            ("n° 9A, 10A", "numéro neuf A, dix A"),
            ("n° 12A, 4K", "numéro douze A, 4K"),
            ("n° 132A et 4G", "numéro cent trente-deux A et 4G"),
            ("n 12A", "n 12A"),
            ("n. 12A", "n. 12A"),
            ("salle 4B", "salle quatre B"),
        ],
    );
    unchanged(
        "fr",
        &[
            "132A",
            "la maison 4B",
            "le 12A et 12B",
            "57-0908M",
            "(64-0206B), par.",
            "un écran 4K",
            "220V",
            "4x4",
            "A4",
            "MP3",
            "3D",
        ],
    );
    check(
        "fr",
        &[
            ("n° 132AB", "numéro 132AB"),
            ("n° 132a", "numéro 132a"),
            ("n° 12345A", "numéro 12345A"),
            ("63-1110E", "63-1110E"),
            ("Apocalypse 2.10b", "Apocalypse deux, dix"),
            ("Ézéchiel 28.13a", "Ézéchiel vingt-huit, treize"),
            ("I Pierre 2.8-9a", "première Pierre deux, huit à neuf"),
            ("3e et 1er", "troisième et premier"),
            ("10h, 5km", "dix heures, cinq kilomètres"),
        ],
    );
    keeps_sentences("fr", &["Voir le n° 132A. Puis la page 12B."]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "fr",
        &[
            (
                "Facture 123456 payée.",
                "Facture un deux trois quatre cinq six payée.",
            ),
            (
                "N° 123456 du dossier.",
                "numéro un deux trois quatre cinq six du dossier.",
            ),
            (
                "La commune compte 12345 habitants.",
                "La commune compte douze mille trois cent quarante-cinq habitants.",
            ),
            (
                "Population (2021) 12 345 habitants.",
                "Population (deux mille vingt et un) douze mille trois cent quarante-cinq habitants.",
            ),
            (
                "En 2024, 12345 Français, surtout jeunes.",
                "En deux mille vingt-quatre, douze mille trois cent quarante-cinq Français, surtout jeunes.",
            ),
            (
                "Paris, 75015 Paris",
                "Paris, soixante-quinze mille quinze Paris",
            ),
        ],
    );
    unchanged("fr", &["De 250-1450 euros."]);
}

#[test]
fn adresses_liens_pseudos_et_hashtags() {
    check(
        "fr",
        &[
            ("user@mail.com", "user arobase mail point com"),
            (
                "Écrivez à jean.dupont@mail.fr.",
                "Écrivez à jean point dupont arobase mail point fr.",
            ),
            ("moi@exemple.fr", "moi arobase exemple point fr"),
            (
                "jean.dupont2@exemple.fr",
                "jean point dupont deux arobase exemple point fr",
            ),
            (
                "prenom_nom-1@mail.fr",
                "prenom tiret bas nom tiret un arobase mail point fr",
            ),
            (
                "Voir https://www.service-public.fr/particuliers?x=1 ou service-public.fr.",
                "Voir w w w point service tiret public point fr barre oblique particuliers ou service tiret public point fr.",
            ),
            (
                "www.example.com/2024",
                "w w w point example point com barre oblique deux mille vingt-quatre",
            ),
            (
                "https://exemple.fr/page/2",
                "exemple point fr barre oblique page barre oblique deux",
            ),
            (
                "exemple.fr/contact",
                "exemple point fr barre oblique contact",
            ),
            ("@handle", "arobase handle"),
            ("#JeSuisLà", "hashtag Je Suis Là"),
            ("#élection", "hashtag élection"),
            ("#1", "numéro un"),
        ],
    );
    unchanged(
        "fr",
        &[
            "C#",
            "F#",
            "# Titre",
            "ok.ca va",
            "il l'a dit.de rien",
            "@",
            "jean@mail",
        ],
    );
    keeps_sentences(
        "fr",
        &[
            "Écrivez à jean@mail.fr. Merci.",
            "Allez sur exemple.fr. Voilà.",
        ],
    );
}

#[test]
fn versions_et_noms_de_fichiers() {
    check(
        "fr",
        &[
            ("v2.3.1", "version deux point trois point un"),
            ("version 2.3.1", "version deux point trois point un"),
            ("Version 2.0.1", "Version deux point zéro point un"),
            ("Version 2.0", "Version deux point zéro"),
            ("version 2.3", "version deux point trois"),
            ("v1.9", "version un point neuf"),
            ("v2.3", "version deux point trois"),
            ("le fichier rapport.pdf.", "le fichier rapport point PDF."),
            ("photo.jpg", "photo point JPG"),
        ],
    );
    unchanged("fr", &["v2", "fichier.xyz", "Jean 3.16x"]);
    check("fr", &[("Jean 3.16", "Jean trois, seize")]);
}

#[test]
fn adresses_postales() {
    check(
        "fr",
        &[
            ("12 av. Foch", "douze avenue Foch"),
            ("12 av. de la Gare", "douze avenue de la Gare"),
            ("Av. des Champs-Élysées", "avenue des Champs-Élysées"),
            ("12 bd Voltaire", "douze boulevard Voltaire"),
            ("12, bd. Haussmann", "douze, boulevard Haussmann"),
            ("3 boul. Saint-Laurent", "trois boulevard Saint-Laurent"),
            ("12 bis rue", "douze bis rue"),
            ("50 av. J.-C.", "cinquante avant Jésus-Christ."),
        ],
    );
    unchanged(
        "fr",
        &[
            "une bd Marvel",
            "la bd de Tintin",
            "av. notre ère",
            "bd Voltaire",
        ],
    );
    check(
        "fr",
        &[
            ("50 av. notre ère", "cinquante av. notre ère"),
            ("av. 3", "av. trois"),
        ],
    );
}

#[test]
fn avant_et_avenue() {
    check(
        "fr",
        &[
            (
                "Né en 63 av. Jésus-Christ",
                "Né en soixante-trois av. Jésus-Christ",
            ),
            ("50 av. JC", "cinquante av. JC"),
            ("300 av. J-C", "trois cents av. J-C"),
            ("200 av. J.C.", "deux cents av. J.C."),
            ("12 bd de Spirou", "douze boulevard de Spirou"),
            ("12 bd. Voltaire", "douze boulevard Voltaire"),
            ("bd. de la Villette", "boulevard de la Villette"),
            (
                "12 av. Foch, 75016 Paris",
                "douze avenue Foch, soixante-quinze zéro un six Paris",
            ),
            (
                "Tél. : 0612345678 ou jean@mail.fr",
                "Téléphone : zéro six, douze, trente-quatre, cinquante-six, soixante-dix-huit ou jean arobase mail point fr",
            ),
        ],
    );
    unchanged(
        "fr",
        &[
            "av. Pâques",
            "av. TVA",
            "av. Noël",
            "Il aime les bd. Moi aussi.",
            "J'ai acheté une bd. Elle est belle.",
            "Il roule sur le boul. Ensuite il tourne.",
            "Aujourd'hui.Fr est rare.",
            "l'exemple.fr",
            "d'aaaa.fr",
        ],
    );
    keeps_sentences(
        "fr",
        &[
            "Il aime les bd. Moi aussi.",
            "J'ai acheté une bd. Elle est belle.",
        ],
    );
}

#[test]
fn numbers_after_an_opening_bracket() {
    check(
        "fr",
        &[
            ("[2 500 kilomètres", "[deux mille cinq cents kilomètres"),
            ("[7 000 hommes]", "[sept mille hommes]"),
            ("(2 500 kilomètres)", "(deux mille cinq cents kilomètres)"),
            ("« 7 000 hommes »", "« sept mille hommes »"),
            ("\"7 000 hommes\"", "\"sept mille hommes\""),
            ("[12]", "[douze]"),
        ],
    );
    unchanged("fr", &["[65-1127M]", "f[2]"]);
    keeps_sentences("fr", &["[7 000 hommes.] Puis."]);
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "fr",
        &[
            (
                "Mar. 10:30, Sam. 10:30",
                "Mar. dix heures trente, Sam. dix heures trente",
            ),
            ("Rom. 10:00", "Rom. dix heures"),
            ("Héb. 10:30 heures", "Héb. dix heures trente"),
            ("Rom. 8:28", "Romains huit, vingt-huit"),
            ("Apoc. 13:3", "Apocalypse treize, trois"),
            ("Héb. 11:1", "Hébreux onze, un"),
            ("Gn 1:1", "Genèse un, un"),
            ("Mt 5:3", "Matthieu cinq, trois"),
            ("És. 53:5", "Ésaïe cinquante-trois, cinq"),
            ("Ezéch. 37:1", "Ézéchiel trente-sept, un"),
            ("Ps. 23:1", "Psaume vingt-trois, un"),
            ("Apocalypse 13.3", "Apocalypse treize, trois"),
            ("Rom. 8.28", "Romains huit, vingt-huit"),
            ("(Jn.5.24)", "(Jean cinq, vingt-quatre)"),
            ("Jean 3.16", "Jean trois, seize"),
            ("1 Jn 5:18", "première Jean cinq, dix-huit"),
            ("Éphésiens 5:18;6:10", "Éphésiens cinq, dix-huit; six, dix"),
            ("Jn 3:16; 4:1", "Jean trois, seize; quatre, un"),
        ],
    );
    unchanged("fr", &["Rev.", "Jn seul", "Mt. Blanc", "Rom.", "Is"]);
    check(
        "fr",
        &[
            ("Col. 3", "Col. trois"),
            ("Jo. 3:16", "Jo. trois, seize"),
            ("Jean 12,5", "Jean douze virgule cinq"),
        ],
    );
    keeps_sentences(
        "fr",
        &["Lisez Jn 3:16. Puis priez.", "Voir (Jn.5.24). Puis."],
    );
}

#[test]
fn the_word_of_the_hour_after_a_clock_time_is_said_once() {
    check(
        "fr",
        &[
            ("à 10:30 heures", "à dix heures trente"),
            ("à 10:00 heures.", "à dix heures."),
            ("10h30 heures", "dix heures trente"),
            ("1:30 heure", "une heure trente"),
            ("Jn 10:30 heures", "Jn dix heures trente"),
            (
                "à 10:30 trente personnes",
                "à dix heures trente trente personnes",
            ),
        ],
    );
    keeps_sentences("fr", &["Venez à 10:30 heures. Merci."]);
}

#[test]
fn phone_numbers_after_a_country_code() {
    unchanged("fr", &["+1 000 visiteurs", "+5 visiteurs"]);
    check(
        "fr",
        &[(
            "+33 6 12 34 56 78",
            "plus trente-trois, six, douze, trente-quatre, cinquante-six, soixante-dix-huit",
        )],
    );
}

#[test]
fn roman_numbered_books_and_comma_references() {
    check(
        "fr",
        &[
            (
                "(I Sam. 15:22-23)",
                "(premier Samuel quinze, vingt-deux à vingt-trois)",
            ),
            ("1 Sam. 15:22", "premier Samuel quinze, vingt-deux"),
            ("II Cor.5:10-11", "deuxième Corinthiens cinq, dix à onze"),
            ("II Cor. 5:10", "deuxième Corinthiens cinq, dix"),
            ("[II Rois 2.12]", "[deuxième Rois deux, douze]"),
            ("I Thess. 4:16", "première Thessaloniciens quatre, seize"),
            ("II Tim. 3:16", "deuxième Timothée trois, seize"),
            ("I Pi. 1:3", "première Pierre un, trois"),
            ("I Jn 1:9", "première Jean un, neuf"),
            ("Actes 3,19-21", "Actes trois, dix-neuf à vingt et un"),
            ("Luc 17,26-36.", "Luc dix-sept, vingt-six à trente-six."),
            ("Lc,17,28-37", "Luc dix-sept, vingt-huit à trente-sept"),
            ("Lc 17,28", "Luc dix-sept, vingt-huit"),
            ("Jean 12,5", "Jean douze virgule cinq"),
            ("Actes 2,38", "Actes deux virgule trente-huit"),
            ("Sam. 10:30", "Sam. dix heures trente"),
        ],
    );
    unchanged("fr", &["Il mesure 3,19-21 cm", "Luc 1,5-2,5 kg", "I Sam."]);
}

#[test]
fn weekdays_and_months_before_times_are_no_books() {
    check(
        "fr",
        &[
            ("le 3 Mar. 10:30", "le trois Mar. dix heures trente"),
            (
                "Rendez-vous 2 Mar. 14:00",
                "Rendez-vous deux Mar. quatorze heures",
            ),
            ("le 1 Sam. 8:45", "le premier Samuel huit, quarante-cinq"),
            ("3 Sam. 10:30", "trois Sam. dix heures trente"),
            ("Louis II Sam. 10:30", "Louis deuxième Samuel dix, trente"),
            (
                "Lisez 1 Sam. 15:22.",
                "Lisez premier Samuel quinze, vingt-deux.",
            ),
            ("1 Sam. 10:00", "un Sam. dix heures"),
            ("II Mar. 5:3", "II Mar. cinq, trois"),
            ("1 Sam. 15:22", "premier Samuel quinze, vingt-deux"),
            (
                "Voir : 1 Sam. 15:22.",
                "Voir : premier Samuel quinze, vingt-deux.",
            ),
            (
                "Lisez 1 Sam. 15:22-23.",
                "Lisez premier Samuel quinze, vingt-deux à vingt-trois.",
            ),
            ("II Sam. 7:12", "deuxième Samuel sept, douze"),
        ],
    );
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged(
        "fr",
        &[
            "Marc 12,50-15",
            "Job 3,5-4",
            "Marc 2,5-3",
            "Jacques 1,5-2",
            "Marc 2,5-3 ans",
        ],
    );
    check("fr", &[("Jacques 1,5-7", "Jacques un, cinq à sept")]);
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "fr",
        &[
            ("(I Pierre 5: 7)", "(première Pierre cinq, sept)"),
            (
                "(1 Thessaloniciens 1: 4-6)",
                "(première Thessaloniciens un, quatre à six)",
            ),
            (
                "(II Cor 5. 18-19)",
                "(deuxième Corinthiens cinq, dix-huit à dix-neuf)",
            ),
            ("(I Jean 1 :9)", "(première Jean un, neuf)"),
            ("(I Jean 1\u{a0}:9)", "(première Jean un, neuf)"),
            ("(I Jean 1\u{202f}:9)", "(première Jean un, neuf)"),
            ("I Jean 1, 9", "première Jean un, neuf"),
            ("(II Tim. 3)", "(deuxième Timothée trois)"),
            (
                "(I Cor. 10: 1-4; Gen. 3:15)",
                "(première Corinthiens dix, un à quatre; Genèse trois, quinze)",
            ),
            (
                "(Rom. 8: 28 ; 9: 1)",
                "(Romains huit, vingt-huit ; neuf, un)",
            ),
            (
                "Lisez I Pierre 5: 7 ce soir.",
                "Lisez première Pierre cinq, sept ce soir.",
            ),
            ("à 6: 10", "à six: dix"),
            ("Jean a 2: 3 enfants", "Jean a deux: trois enfants"),
            (
                "Chapitre 5. 18 personnes sont venues.",
                "Chapitre cinq. dix-huit personnes sont venues.",
            ),
            (
                "Il cite Jean 5. 18 hommes sont venus.",
                "Il cite Jean cinq. dix-huit hommes sont venus.",
            ),
            (
                "Lisez Jean 3: 16 ce soir.",
                "Lisez Jean trois: seize ce soir.",
            ),
            ("Il a 2 Jean 3 fois", "Il a deux Jean trois fois"),
            ("Il est 6 : 10.", "Il est six : dix."),
            ("Rom. 8. 28 personnes", "Rom. huit. vingt-huit personnes"),
            ("Lisez 1 Jean 3.", "Lisez première Jean trois."),
        ],
    );
    keeps_sentences(
        "fr",
        &[
            "Chapitre 5. 18 personnes sont venues.",
            "Il cite Jean 5. 18 hommes sont venus.",
            "Rom. 8. 28 personnes",
            "Il cite Jean 5. 18.",
            "Lisez Jean 5. 18.",
        ],
    );
}

#[test]
fn spaced_references_before_no_time_or_sentence_end() {
    check(
        "fr",
        &[
            ("Rom. 5: 00.", "Rom. cinq: zéro zéro."),
            ("Mar 5: 30", "Mar cinq: trente"),
            ("Sam 5: 30", "Sam cinq: trente"),
            ("Sam 10:30", "Sam dix heures trente"),
            ("Il a vu 2 Pierre 3.", "Il a vu deuxième Pierre trois."),
            ("Tim 3:16 heures", "Tim trois heures seize"),
            ("Tim 10:00", "Tim dix heures"),
            ("Rendez-vous Sam 6: 10.", "Rendez-vous Sam six: dix."),
            ("(Jean 3: 16-4: 2)", "(Jean trois, seize à quatre, deux)"),
            ("Lisez Jean 5. 18.", "Lisez Jean cinq. dix-huit."),
            ("Il cite Jean 5. 18.", "Il cite Jean cinq. dix-huit."),
            ("(Jean 5. 18; 6. 2)", "(Jean cinq, dix-huit; six, deux)"),
        ],
    );
    keeps_sentences(
        "fr",
        &[
            "Rom. 5: 00.",
            "Rendez-vous Sam 6: 10.",
            "Il a vu 2 Pierre 3.",
        ],
    );
}

#[test]
fn abbreviated_numbered_books_of_sermon_texts() {
    check(
        "fr",
        &[
            ("(II Sam 6: 1-11)", "(deuxième Samuel six, un à onze)"),
            (
                "(II Chron 26: 16-21)",
                "(deuxième Chroniques vingt-six, seize à vingt et un)",
            ),
            ("(I Tim 3:16)", "(première Timothée trois, seize)"),
            (
                "(II Tim 3.16-17)",
                "(deuxième Timothée trois, seize à dix-sept)",
            ),
            (
                "(I Thess 5.23)",
                "(première Thessaloniciens cinq, vingt-trois)",
            ),
            ("(I Tess. 4:16)", "(première Thessaloniciens quatre, seize)"),
            ("(I Thés 4:16)", "(première Thessaloniciens quatre, seize)"),
            ("(I Pier 1:3)", "(première Pierre un, trois)"),
            ("(II Roi 2:11)", "(deuxième Rois deux, onze)"),
            ("(II Thim. 3:16)", "(deuxième Timothée trois, seize)"),
        ],
    );
}

#[test]
fn numbered_book_abbreviations_are_books_only_after_their_number() {
    check(
        "fr",
        &[
            ("Le Roi 10:30.", "Le Roi dix heures trente."),
            ("Le Roi 3:16.", "Le Roi trois heures seize."),
            ("Le Roi 5: 30.", "Le Roi cinq: trente."),
            ("Tess 5:30", "Tess cinq heures trente"),
            ("Pier 10:30", "Pier dix heures trente"),
            ("Thess 10:30", "Thess dix heures trente"),
            ("Chron 10:30", "Chron dix heures trente"),
            ("Tim 10:30", "Tim dix heures trente"),
            ("Tim 3:16", "Tim trois heures seize"),
            ("Le Thés 3,5", "Le Thés trois virgule cinq"),
        ],
    );
}

#[test]
fn spaced_period_references_before_quotes_and_after_verse_ranges() {
    check(
        "fr",
        &[
            (
                "Lisons St Jean 11. 25-26",
                "Lisons Saint Jean onze, vingt-cinq à vingt-six",
            ),
            (
                "Dans Jean 6. 37 & 44 dit,",
                "Dans Jean six, trente-sept et quarante-quatre dit,",
            ),
            ("« Jean 5. 18 »", "« Jean cinq, dix-huit »"),
            ("“Jean 5. 18”", "“Jean cinq, dix-huit”"),
            ("Lisez Jean 5. 18.", "Lisez Jean cinq. dix-huit."),
            ("Lisez Jean 5. 18", "Lisez Jean cinq. dix-huit"),
            ("Lisez Jean 5. 1, 2", "Lisez Jean cinq, un, deux"),
            (
                "Il cite Jean 5. 18 hommes.",
                "Il cite Jean cinq. dix-huit hommes.",
            ),
        ],
    );
    keeps_sentences(
        "fr",
        &[
            "Lisez Jean 5. 18.",
            "Lisez Jean 5. 18",
            "Il cite Jean 5. 18 hommes.",
        ],
    );
}

#[test]
fn abbreviations_of_sermon_texts_with_their_period() {
    check(
        "fr",
        &[
            ("(Phil. 3:16)", "(Philippiens trois, seize)"),
            ("Voir Phil. 4:13.", "Voir Philippiens quatre, treize."),
            ("PHIL. 3:16", "Philippiens trois, seize"),
            ("(Ro. 3:16)", "(Romains trois, seize)"),
            ("(I Sam. 3:16)", "(premier Samuel trois, seize)"),
            ("(Tite. 3:16)", "(Tite trois, seize)"),
            ("[Jean. 3.16]", "[Jean trois, seize]"),
            ("Voir Tite. 3:16", "Voir Tite. trois, seize"),
            ("(Sam. 3:16)", "(Sam. trois heures seize)"),
            ("Phil 10:30", "Philippiens dix, trente"),
            ("Ro 10:30", "Ro dix heures trente"),
            ("Math 10:30", "Math dix heures trente"),
            ("Tess 5:30", "Tess cinq heures trente"),
            ("Phil. 10:00", "Phil. dix heures"),
            ("Math. 10:00", "Math. dix heures"),
            ("Tess. 10:00", "Tess. dix heures"),
            ("Math. 10:30", "Math. dix heures trente"),
            (
                "Moyenne en Math. 12,5.",
                "Moyenne en Math. douze virgule cinq.",
            ),
            (
                "Rendez-vous avec Tess. 10:30.",
                "Rendez-vous avec Tess. dix heures trente.",
            ),
        ],
    );
    keeps_sentences("fr", &["Voir Tite. 3:16", "Rendez-vous avec Tess. 10:30."]);
}

#[test]
fn abbreviations_glued_chapters_and_english_names_of_sermon_texts() {
    check(
        "fr",
        &[
            ("(Eph 4.30)", "(Éphésiens quatre, trente)"),
            ("Eph 4:30", "Éphésiens quatre, trente"),
            ("(Matt 4.1)", "(Matthieu quatre, un)"),
            ("(Rom 8.1-2)", "(Romains huit, un à deux)"),
            ("(Apo 5.1)", "(Apocalypse cinq, un)"),
            ("(Héb 11.24)", "(Hébreux onze, vingt-quatre)"),
            ("(Gal 6.14)", "(Galates six, quatorze)"),
            ("(Exo 13.21)", "(Exode treize, vingt et un)"),
            ("(Phil 2.5)", "(Philippiens deux, cinq)"),
            ("(Mal 4.5-6)", "(Malachie quatre, cinq à six)"),
            ("(Act 2.36)", "(Actes deux, trente-six)"),
            ("(Eze 1.15)", "(Ézéchiel un, quinze)"),
            ("(Esa 35.8)", "(Ésaïe trente-cinq, huit)"),
            (
                "(I Thes 1.2-6)",
                "(première Thessaloniciens un, deux à six)",
            ),
            ("(Gen 2.7)", "(Genèse deux, sept)"),
            ("(Matth 24.27)", "(Matthieu vingt-quatre, vingt-sept)"),
            ("(Prov 9.23)", "(Proverbes neuf, vingt-trois)"),
            ("(Deut 23.2)", "(Deutéronome vingt-trois, deux)"),
            ("(Éph 1.3)", "(Éphésiens un, trois)"),
            (
                "(Mat. 11.28-29)",
                "(Matthieu onze, vingt-huit à vingt-neuf)",
            ),
            ("(Rom 8:14)", "(Romains huit, quatorze)"),
            ("(Matt 24:12)", "(Matthieu vingt-quatre, douze)"),
            ("(Gen 2:18)", "(Genèse deux, dix-huit)"),
            ("(Héb 13:12)", "(Hébreux treize, douze)"),
            ("(Esaie 7:14)", "(Ésaïe sept, quatorze)"),
            ("(Romans 16:25)", "(Romains seize, vingt-cinq)"),
            ("(Hebrews 11:1)", "(Hébreux onze, un)"),
            ("(Exodus 3:14)", "(Exode trois, quatorze)"),
            ("(Mark 4:20)", "(Mark quatre, vingt)"),
            ("; John 5:24", "; John cinq heures vingt-quatre"),
            ("(Romain 8:22)", "(Romain huit, vingt-deux)"),
            ("(Mathieu 5:13)", "(Mathieu cinq, treize)"),
            (
                "Apocalypse 2.10 : “Ne crains pas”",
                "Apocalypse deux, dix : “Ne crains pas”",
            ),
            (
                "l’accomplissement d’Actes 2.38 : “Repentez-vous”",
                "l’accomplissement d’Actes deux, trente-huit : “Repentez-vous”",
            ),
            ("(Actes14:22)", "(Actes quatorze, vingt-deux)"),
            ("(Esaïe53:1)", "(Esaïe cinquante-trois, un)"),
            ("(Psaume116.11)", "(Psaume cent seize, onze)"),
            ("(I Pierre1:3)", "(première Pierre un, trois)"),
            ("(I Jean3.9)", "(première Jean trois, neuf)"),
            ("(Romains7:1)", "(Romains sept, un)"),
            ("(Jér. 20:7- 11)", "(Jérémie vingt, sept à onze)"),
            ("(Dan 10.7-13)", "(Dan dix, sept à treize)"),
            ("(Isa 53.4-5)", "(Isa cinquante-trois, quatre à cinq)"),
            ("(Jos 1.3)", "(Jos un, trois)"),
        ],
    );
}

#[test]
fn first_names_words_and_numbers_stay_before_times_and_decimals() {
    check(
        "fr",
        &[
            (
                "Rendez-vous avec Dan 10:30.",
                "Rendez-vous avec Dan dix heures trente.",
            ),
            ("Mark 4:20", "Mark quatre heures vingt"),
            ("Jos 10:12", "Jos dix heures douze"),
            ("(Jos 10:12)", "(Jos dix, douze)"),
            ("Matt 10:00", "Matt dix heures"),
            ("Rom 10:00", "Rom dix heures"),
            ("Eph 10:30 heures", "Eph dix heures trente"),
            ("Jean 10:05", "Jean dix, cinq"),
            ("Mal 10:00", "Mal dix heures"),
            ("Le Mal 3,5", "Le Mal trois virgule cinq"),
            ("Rom 3,5 kg", "Rom trois virgule cinq kilogrammes"),
            ("Il pèse 2.5 kg", "Il pèse 2.5 kg"),
            ("Le Gen 2.0 est sorti", "Le Gen 2.0 est sorti"),
            ("Jos 1.500 personnes", "Jos mille cinq cents personnes"),
            ("COVID19:30", "COVID19:30"),
            ("Ex3:14", "Ex3:14"),
            ("l'Est. 3,5", "l'Est. trois virgule cinq"),
            ("(Dan 10:00)", "(Dan dix heures)"),
            (
                "Moyenne en Math. 12,5.",
                "Moyenne en Math. douze virgule cinq.",
            ),
            ("Isa 10:30", "Isa dix heures trente"),
        ],
    );
    keeps_sentences("fr", &["Rendez-vous avec Dan 10:30."]);
}

#[test]
fn zero_led_numbers_long_decimals_and_articles_keep_books_from_times() {
    check(
        "fr",
        &[
            ("Psaume 119:05", "Psaume cent dix-neuf, cinq"),
            ("Jean 25:05", "Jean vingt-cinq, cinq"),
            ("Jean 10:05", "Jean dix, cinq"),
            ("Gen 2:0", "Genèse deux, zéro"),
            ("Romains 7:01", "Romains sept, un"),
            ("Rom 10:05", "Romains dix, cinq"),
            ("Gen 2:07", "Genèse deux, sept"),
            ("Eph 00:30", "Eph zéro heure trente"),
            ("Eph 07:30", "Eph sept heures trente"),
            ("Rom 0:30", "Rom zéro heure trente"),
            ("Rom 0.5", "Rom 0.5"),
            ("Mark 0.5", "Mark 0.5"),
            ("Eph 3.14159", "Eph 3.14159"),
            ("Eph 4.1234", "Eph 4.1234"),
            ("Jean 3.1415", "Jean trois, mille quatre cent quinze"),
            ("Gen 2.500", "Gen deux mille cinq cents"),
            ("Eph 4.300", "Eph quatre mille trois cents"),
            ("(Ps 119.105)", "(Psaume cent dix-neuf, cent cinq)"),
            ("Le Gen 2.0 est sorti", "Le Gen 2.0 est sorti"),
            ("le Mal 10:30", "le Mal dix heures trente"),
            ("Le Mal 3.5", "Le Mal 3.5"),
            ("les Rom 10:30", "les Romains dix, trente"),
            ("le Deut 10:30", "le Deutéronome dix, trente"),
            ("Le Rom 8:14 est", "Le Romains huit, quatorze est"),
            ("(Rom 8:14)", "(Romains huit, quatorze)"),
            ("Le Rom. 8:14", "Le Romains huit, quatorze"),
            ("(10, Dan 10:30)", "(dix, Dan dix heures trente)"),
        ],
    );
}

#[test]
fn first_names_cite_their_book_in_lists_of_references() {
    check(
        "fr",
        &[
            (
                "(Romains 3:23, Mathieu 5:13)",
                "(Romains trois, vingt-trois, Mathieu cinq, treize)",
            ),
            (
                "(Jean 3:16, John 5:24)",
                "(Jean trois, seize, John cinq, vingt-quatre)",
            ),
            ("(cf. Mark 4:20)", "(confer Mark quatre, vingt)"),
            ("(St. Luke 8:14)", "(Saint Luke huit, quatorze)"),
            ("Saint Luke 8:14", "Saint Luke huit heures quatorze"),
            (
                "Lundi ; Dan 10:30 ; Mark 14:00",
                "Lundi ; Dan dix heures trente ; Mark quatorze heures",
            ),
            (
                "Programme ; Mark 10:30 ; Dan 11:15",
                "Programme ; Mark dix heures trente ; Dan onze heures quinze",
            ),
            (
                "(Jean 3:16 ; John 3:17)",
                "(Jean trois, seize ; John trois, dix-sept)",
            ),
            ("avec Paul, Dan 10:30", "avec Paul, Dan dix heures trente"),
            (
                "(avec Paul, Dan 10:30)",
                "(avec Paul, Dan dix heures trente)",
            ),
        ],
    );
}

#[test]
fn verses_of_three_digits_pure_abbreviations_and_cited_lists() {
    check(
        "fr",
        &[
            ("Ps 119.105.", "Psaume cent dix-neuf, cent cinq."),
            ("Ps 119.105 dit", "Psaume cent dix-neuf, cent cinq dit"),
            (
                "Ps 119.105 et 106",
                "Psaume cent dix-neuf, cent cinq et cent six",
            ),
            ("Ps 119.105 :", "Psaume cent dix-neuf, cent cinq :"),
            ("Ps 119.105 »", "Psaume cent dix-neuf, cent cinq »"),
            ("Ps. 119.105.", "Psaume cent dix-neuf, cent cinq."),
            ("Gen 2.500 personnes", "Gen deux mille cinq cents personnes"),
            ("Eph 4.300 €", "Eph quatre mille trois cents euros"),
            ("Eph 4.177", "Eph quatre mille cent soixante-dix-sept"),
            ("le Ps 23:1", "le Psaume vingt-trois, un"),
            ("le Ps 23.1", "le Psaume vingt-trois, un"),
            ("du Ps 119.105", "du Psaume cent dix-neuf, cent cinq"),
            ("les Ac 2:38", "les Actes deux, trente-huit"),
            ("la Jn 3:16", "la Jean trois, seize"),
            ("la Gn 1:1", "la Genèse un, un"),
            ("selon le Mt 5:3", "selon le Matthieu cinq, trois"),
            ("le Ct 2:4", "le Cantique deux, quatre"),
            ("le Gal 10:30", "le Galates dix, trente"),
            ("le Dan 10.7", "le Dan 10.7"),
            ("Rom. 8:01", "Romains huit, un"),
            ("Rom. 8.01", "Romains huit, un"),
            ("Eph. 07:30", "Éphésiens sept, trente"),
            (
                "(Salle 3, Mark 10:30)",
                "(Salle trois, Mark dix heures trente)",
            ),
            (
                "(10:30, Dan 10:30)",
                "(dix heures trente, Dan dix heures trente)",
            ),
            (
                "(chambre 12; Dan 10:30)",
                "(chambre douze; Dan dix heures trente)",
            ),
            (
                "(Jean 1:1-14, John 5:24)",
                "(Jean un, un à quatorze, John cinq, vingt-quatre)",
            ),
            (
                "(Matt. 13:23; Mark 4:20)",
                "(Matthieu treize, vingt-trois; Mark quatre, vingt)",
            ),
            (
                "(Matt.24:36; Mark 13:32)",
                "(Matthieu vingt-quatre, trente-six; Mark treize, trente-deux)",
            ),
            (
                "(Jean 1:1-14; St. Luke 8:14)",
                "(Jean un, un à quatorze; Saint Luke huit, quatorze)",
            ),
            ("Rue Saint John 10:30", "Rue Saint John dix heures trente"),
            ("cf Dan 10:30", "cf Dan dix heures trente"),
        ],
    );
}
