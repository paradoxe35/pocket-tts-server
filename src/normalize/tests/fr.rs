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
fn false_positives() {
    unchanged(
        "fr",
        &[
            "Version 2.0.1",
            "v1.9",
            "www.example.com/2024",
            "COVID-19",
            "x86_64",
            "3D",
            "4K",
            "24/7",
            "192.168.1.1",
            "moi@exemple.fr",
            "USA",
            "ONU",
            "a+b",
            "f(42)",
            "Jean 3.16a",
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
        ],
    );
}
