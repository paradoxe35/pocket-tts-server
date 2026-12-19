use super::{check, keeps_sentences, unchanged};

#[test]
fn basics() {
    check(
        "pt",
        &[
            (
                "Em 25 de julho de 1965, às 12h30, 1.000 pessoas, 2,5 %.",
                "Em vinte e cinco de julho de mil novecentos e sessenta e cinco, às doze horas e trinta, mil pessoas, dois vírgula cinco por cento.",
            ),
            (
                "Custa 1 €, 2 £, 45,50 €.",
                "Custa um euro, duas libras, quarenta e cinco euros e cinquenta centavos.",
            ),
            (
                "O Sr. Silva, o 1º e a 2ª",
                "O senhor Silva, o primeiro e a segunda",
            ),
            (
                "15/03/2024, nº 7",
                "quinze de março de dois mil e vinte e quatro, número sete",
            ),
            ("16, 17, 19", "dezesseis, dezessete, dezenove"),
            ("às 1:00, 21h", "às uma, vinte e uma horas"),
            (
                "João Paulo II, Luís XIV, século XIX",
                "João Paulo segundo, Luís quatorze, século dezenove",
            ),
            ("1 kg", "um quilograma"),
        ],
    );
    unchanged("pt", &["3.5", "2°", "Version 2.0.1"]);
}

#[test]
fn cardinals() {
    check(
        "pt",
        &[
            ("0", "zero"),
            ("1", "um"),
            ("14", "quatorze"),
            ("21", "vinte e um"),
            ("99", "noventa e nove"),
            ("100", "cem"),
            ("101", "cento e um"),
            ("102", "cento e dois"),
            ("200", "duzentos"),
            ("500", "quinhentos"),
            ("1001", "mil e um"),
            ("1100", "mil e cem"),
            ("1200", "mil e duzentos"),
            ("1.234", "mil duzentos e trinta e quatro"),
            ("2300", "dois mil e trezentos"),
            ("21.000", "vinte e um mil"),
            ("1.000.000", "um milhão"),
            ("1.500.000", "um milhão e quinhentos mil"),
            ("2.000.000", "dois milhões"),
            ("-5", "menos cinco"),
        ],
    );
}

#[test]
fn gender_agreement() {
    check(
        "pt",
        &[
            ("às 1:00", "às uma"),
            ("às 2:00", "às duas"),
            ("às 21:00", "às vinte e uma"),
            ("às 22:45", "às vinte e duas e quarenta e cinco"),
            ("1 £", "uma libra"),
            ("21 £", "vinte e uma libras"),
            ("22 £", "vinte e duas libras"),
            ("200 £", "duzentas libras"),
            ("500 £", "quinhentas libras"),
            ("21.000 £", "vinte e uma mil libras"),
            ("1.200.000 £", "um milhão e duzentas mil libras"),
            ("2.000.000 £", "dois milhões de libras"),
            ("2 €", "dois euros"),
            ("200 €", "duzentos euros"),
            ("1 °C", "um grau Celsius"),
            ("2 °C", "dois graus Celsius"),
        ],
    );
}

#[test]
fn ordinals() {
    check(
        "pt",
        &[
            ("1.º", "primeiro"),
            ("1.ª", "primeira"),
            ("1º lugar", "primeiro lugar"),
            ("2ª vez", "segunda vez"),
            ("10º", "décimo"),
            ("21º", "vigésimo primeiro"),
            ("100º", "centésimo"),
            ("1° lugar", "primeiro lugar"),
        ],
    );
    unchanged("pt", &["1ºb", "2°", "25°"]);
}

#[test]
fn decimals_percent_and_currency() {
    check(
        "pt",
        &[
            ("3,14", "três vírgula quatorze"),
            ("0,5", "zero vírgula cinco"),
            (
                "1.234,56",
                "mil duzentos e trinta e quatro vírgula cinquenta e seis",
            ),
            ("2,5%", "dois vírgula cinco por cento"),
            ("10 %", "dez por cento"),
            ("10 €", "dez euros"),
            ("0,50 €", "cinquenta centavos"),
            ("0,01 €", "um centavo"),
            ("1,01 €", "um euro e um centavo"),
            ("$45", "quarenta e cinco dólares"),
            ("$1,99", "um dólar e noventa e nove centavos"),
            ("1.000.000 €", "um milhão de euros"),
            ("2.000.000 €", "dois milhões de euros"),
            ("1,5 €", "um vírgula cinco euros"),
            ("$5 mil", "cinco mil dólares"),
            ("$2,5 milhões", "dois vírgula cinco milhões de dólares"),
            ("$2 milhões. Depois", "dois milhões de dólares. Depois"),
            ("R$ 3 bilhões hoje", "três bilhões de reais hoje"),
        ],
    );
}

#[test]
fn times() {
    check(
        "pt",
        &[
            ("às 12:30", "às doze e trinta"),
            ("às 13:05", "às treze e cinco"),
            ("12h30", "doze horas e trinta"),
            ("12h", "doze horas"),
            ("1h", "uma hora"),
            ("1h30", "uma hora e trinta"),
            ("2h15", "duas horas e quinze"),
            ("23h59", "vinte e três horas e cinquenta e nove"),
            ("0h30", "zero hora e trinta"),
            ("à 0:00", "à zero hora"),
            ("das 9h às 18h", "das nove horas às dezoito horas"),
            ("9h-18h", "nove horas a dezoito horas"),
        ],
    );
    unchanged("pt", &["12h3", "12:60", "h30"]);
}

#[test]
fn dates_years_and_ranges() {
    check(
        "pt",
        &[
            (
                "25 de julho de 1965",
                "vinte e cinco de julho de mil novecentos e sessenta e cinco",
            ),
            ("1º de janeiro", "primeiro de janeiro"),
            ("1° de janeiro", "primeiro de janeiro"),
            ("01/01/2000", "primeiro de janeiro de dois mil"),
            ("2024-03-15", "quinze de março de dois mil e vinte e quatro"),
            ("em 1965", "em mil novecentos e sessenta e cinco"),
            ("em 2024", "em dois mil e vinte e quatro"),
            ("1-20", "um a vinte"),
            ("páginas 10-20", "páginas dez a vinte"),
            (
                "1965-1970",
                "mil novecentos e sessenta e cinco a mil novecentos e setenta",
            ),
        ],
    );
    unchanged("pt", &["20-1", "2024-13-45", "COVID-19"]);
}

#[test]
fn references_units_and_symbols() {
    check(
        "pt",
        &[
            ("João 3:16", "João três, dezesseis"),
            ("Gênesis 1:1-3", "Gênesis um, um a três"),
            ("50 km/h", "cinquenta quilômetros por hora"),
            ("1 km", "um quilômetro"),
            ("3,5 kg", "três vírgula cinco quilogramas"),
            ("1 m²", "um metro quadrado"),
            ("25 °C", "vinte e cinco graus Celsius"),
            ("-5 °C", "menos cinco graus Celsius"),
            ("1/2", "um meio"),
            ("3/4", "três quartos"),
            ("§ 53", "parágrafo cinquenta e três"),
            ("§§ 1-3", "parágrafos um a três"),
            ("A & B", "A e B"),
            ("ele e/ou ela", "ele e ou ela"),
            ("2 + 2 = 4", "dois mais dois igual a quatro"),
            ("#1", "número um"),
            ("~50", "cerca de cinquenta"),
        ],
    );
    unchanged("pt", &["A&B", "e/", "km/h", "a/b"]);
}

#[test]
fn roman_numerals() {
    check(
        "pt",
        &[
            ("Dom Pedro II", "Dom Pedro segundo"),
            ("Pedro I", "Pedro primeiro"),
            ("Dom João VI", "Dom João sexto"),
            ("Luís XIV", "Luís quatorze"),
            ("Carlos V", "Carlos quinto"),
            ("Maria I", "Maria primeira"),
            ("Elizabeth II", "Elizabeth segunda"),
            ("João XXIII", "João vinte e três"),
            ("século XIX", "século dezenove"),
            ("século XXI", "século vinte e um"),
            ("capítulo III", "capítulo três"),
            ("Fase I", "Fase um"),
            ("Tipo V", "Tipo cinco"),
            ("Anexo III", "Anexo três"),
        ],
    );
    unchanged(
        "pt",
        &[
            "I",
            "X",
            "CV",
            "MIX",
            "Geração X",
            "Malcolm X",
            "Raios X",
            "a XIV edição",
            "Luís XL",
        ],
    );
}

#[test]
fn abbreviations() {
    check(
        "pt",
        &[
            ("Sra. Costa", "senhora Costa"),
            ("Srta. Lima", "senhorita Lima"),
            ("Dr. Souza", "doutor Souza"),
            ("Dra. Ana", "doutora Ana"),
            ("Prof. Lima", "professor Lima"),
            ("Profa. Ana", "professora Ana"),
            ("n.º 5", "número cinco"),
            ("N.º 4", "número quatro"),
            ("nº 5", "número cinco"),
            ("pág. 5", "página cinco"),
            ("págs. 5-7", "páginas cinco a sete"),
            ("art. 5", "artigo cinco"),
            ("cap. 3", "capítulo três"),
            ("vol. 2", "volume dois"),
            ("p. ex. isto", "por exemplo isto"),
            ("Av. Paulista", "avenida Paulista"),
            ("em 300 a.C. e", "em trezentos antes de Cristo e"),
            ("em 79 d.C.", "em setenta e nove depois de Cristo."),
            ("em 300 a. C. e", "em trezentos antes de Cristo e"),
            ("livros, etc. E mais", "livros, etcétera. E mais"),
        ],
    );
    unchanged(
        "pt",
        &["Sr", "o sr. de", "J. D. Salinger", "pág. cinco", "etcétera"],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "pt",
        &[
            "x86_64",
            "COVID-19",
            "MP3",
            "3D",
            "1,2,3",
            "f(42)",
            "sem números aqui.",
        ],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "pt",
        &[
            "Nasceu em 1965. Morreu em 2024.",
            "Custou 45,50 €. Depois, nada.",
            "Era o século XIX. Fim.",
            "Livros, cadernos, etc. Depois.",
            "Às 12h30? Sim!",
        ],
    );
}

#[test]
fn numbers_agree_with_the_noun_after_them() {
    check(
        "pt",
        &[
            ("1 casa", "uma casa"),
            ("2 pessoas", "duas pessoas"),
            ("21 pessoas", "vinte e uma pessoas"),
            ("200 pessoas", "duzentas pessoas"),
            ("1 livro", "um livro"),
            ("2 livros", "dois livros"),
            ("1 de cada", "um de cada"),
            ("01 casas", "zero um casas"),
        ],
    );
}

#[test]
fn first_of_the_month_and_reais() {
    check(
        "pt",
        &[
            ("1 de janeiro", "primeiro de janeiro"),
            ("1 de janeiro de 2000", "primeiro de janeiro de dois mil"),
            (
                "1 de março de 2024",
                "primeiro de março de dois mil e vinte e quatro",
            ),
            ("2 de janeiro", "dois de janeiro"),
            ("1 de Janeiro", "primeiro de Janeiro"),
            ("R$ 10", "dez reais"),
            ("R$10", "dez reais"),
            ("R$ 1", "um real"),
            ("R$ 1,50", "um real e cinquenta centavos"),
            ("R$ 0,50", "cinquenta centavos"),
            ("R$ 1.000.000", "um milhão de reais"),
            ("R$ 2,5 milhões", "dois vírgula cinco milhões de reais"),
        ],
    );
    check("pt", &[("1 de dezembrox", "um de dezembrox")]);
    unchanged("pt", &["R$", "R$x", "R$ 10x"]);
}

#[test]
fn a_capitalized_word_before_a_time() {
    check("pt", &[("Reunião 9:00", "Reunião nove")]);
}

#[test]
fn capitals() {
    check(
        "pt",
        &[
            ("EU VI O FILME ONTEM.", "Eu vi o filme ontem."),
            (
                "D. PEDRO II FOI IMPERADOR.",
                "D. Pedro segundo foi imperador.",
            ),
            (
                "PROIBIDO ESTACIONAR. ÁREA RESTRITA.",
                "Proibido estacionar. Área restrita.",
            ),
            ("O SENHOR É O MEU PASTOR.", "O senhor é o meu pastor."),
            ("CAPÍTULO VI", "Capítulo seis"),
            ("o SENHOR é bom", "o Senhor é bom"),
            ("AÇÃO E CORAÇÃO", "Ação e coração"),
        ],
    );
    unchanged("pt", &["a ONU e o PIB do Brasil", "o MP3 e os PDFs"]);
}

#[test]
fn regnal_numerals_and_titles_in_capitals() {
    check(
        "pt",
        &[
            ("EU VI A CASA.", "Eu vi a casa."),
            ("O SR. SILVA CHEGOU.", "O senhor Silva chegou."),
            ("NÃO OBRIGADO.", "Não obrigado."),
        ],
    );
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "pt",
        &[
            (
                "E Jesus respondeu-lhes: EU SOU O CAMINHO E A VERDADE, ninguém vem.",
                "E Jesus respondeu-lhes: eu sou o caminho e a verdade, ninguém vem.",
            ),
            (
                "Olhou para o bolo e disse NÃO É PARA MIM, obrigada.",
                "Olhou para o bolo e disse não é para mim, obrigada.",
            ),
            (
                "Pára JÁ COM ISSO, antes que alguém se magoe.",
                "Pára já com isso, antes que alguém se magoe.",
            ),
            (
                "Falaram DA UE E DOS EUA durante horas.",
                "Falaram da UE e dos EUA durante horas.",
            ),
            (
                "Ele disse: EU NÃO SEI NADA disso.",
                "Ele disse: eu não sei nada disso.",
            ),
            (
                "Disseram que A UE E OS EUA SÃO aliados.",
                "Disseram que a UE e os EUA são aliados.",
            ),
            (
                "Ele disse: AÍ JÁ SÓ RESTA ISSO, e saiu.",
                "Ele disse: aí já só resta isso, e saiu.",
            ),
            (
                "Ele disse: EU IA SAIR AGORA, mas ficou.",
                "Ele disse: eu ia sair agora, mas ficou.",
            ),
            (
                "Eles disseram que A IA GENERATIVA MUDOU tudo.",
                "Eles disseram que a ia generativa mudou tudo.",
            ),
            (
                "Ela disse: USE ISSO AGORA, e saiu.",
                "Ela disse: use isso agora, e saiu.",
            ),
            (
                "Ele disse: EU VOU SAIR JA, e saiu.",
                "Ele disse: eu vou sair já, e saiu.",
            ),
            (
                "Ele disse: EU VOU SAIR JÁ, e saiu.",
                "Ele disse: eu vou sair já, e saiu.",
            ),
            (
                "Ela disse: SO ISSO ATE AMANHA, e saiu.",
                "Ela disse: só isso até amanha, e saiu.",
            ),
            (
                "Ela disse: SÓ ISSO ATÉ AMANHÃ, e saiu.",
                "Ela disse: só isso até amanhã, e saiu.",
            ),
            (
                "Ele disse: HA MUITO TEMPO, e saiu.",
                "Ele disse: há muito tempo, e saiu.",
            ),
            (
                "Ele disse: HÁ MUITO TEMPO, e saiu.",
                "Ele disse: há muito tempo, e saiu.",
            ),
            (
                "Disseram que OS USA E A UE SAO aliados.",
                "Disseram que os USA e a UE são aliados.",
            ),
        ],
    );
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "pt",
        &[
            ("Há UM Deus.", "Há um Deus."),
            ("EU SEI que ele vive.", "Eu sei que ele vive."),
            ("EU acredito nele.", "Eu acredito nele."),
            ("NAO sei nada.", "Não sei nada."),
            ("Isto NÃO é verdade.", "Isto não é verdade."),
            ("IA ELE para casa.", "Ia ele para casa."),
            ("Leia JOÃO 3:16 hoje.", "Leia João três, dezesseis hoje."),
            ("Chegou em 5 DE MAIO.", "Chegou em cinco de maio."),
            ("Correu 10 KM ontem.", "Correu dez KM ontem."),
            (
                "No CAPÍTULO IV, LUÍS XIV leu.",
                "No capítulo quatro, Luís quatorze leu.",
            ),
            ("HÁ UM SÓ DEUS.", "Há um só deus."),
            ("O SENHOR é bom.", "O Senhor é bom."),
        ],
    );
    unchanged(
        "pt",
        &[
            "A IA mudou tudo.",
            "Os EUA, a UE, a ONU e a OTAN.",
            "A Revista TIME saiu.",
        ],
    );
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "pt",
        &[
            (
                "e NÃO O GREGO era a língua do povo.",
                "e não o grego era a língua do povo.",
            ),
            ("A IA GENERATIVA chegou.", "A ia generativa chegou."),
        ],
    );
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "pt",
        &[
            (
                "veja (ROM. 8:14) hoje.",
                "veja (Romanos oito, quatorze) hoje.",
            ),
            (
                "veja (ROM. 4: 11-12) hoje.",
                "veja (Romanos quatro, onze a doze) hoje.",
            ),
            (
                "como diz MAL. 4:6 na Bíblia.",
                "como diz Malaquias quatro, seis na Bíblia.",
            ),
            ("Leia ROM. 8:3 hoje.", "Leia Romanos oito, três hoje."),
            (
                "Ele chega ÀS 10:30 amanhã.",
                "Ele chega às dez e trinta amanhã.",
            ),
            ("Leia GÊN. 1:1 hoje.", "Leia Gênesis um, um hoje."),
            (
                "O PSG 2:1 contra o Porto.",
                "O PSG dois, um contra o Porto.",
            ),
            (
                "Ligue para a TAP. 10:30 é a hora.",
                "Ligue para a TAP. dez e trinta é a hora.",
            ),
        ],
    );
}

#[test]
fn short_sentences_of_common_words_in_capitals() {
    check(
        "pt",
        &[
            ("Há um Deus. EU SEI.", "Há um Deus. Eu sei."),
            ("Ele perguntou. NÃO. Nunca.", "Ele perguntou. Não. Nunca."),
        ],
    );
}

#[test]
fn bible_references() {
    check(
        "pt",
        &[
            (
                "1 João 5:18; 6:10",
                "primeira João cinco, dezoito; seis, dez",
            ),
            ("I Coríntios 13:4", "primeira Coríntios treze, quatro"),
            ("2 Reis 2:11", "segundo Reis dois, onze"),
            ("Rm 8,28-30", "Romanos oito, vinte e oito a trinta"),
            ("1 Jo 3,16", "primeira João três, dezesseis"),
            (
                "Rm 8:28, 31, 35",
                "Romanos oito, vinte e oito, trinta e um, trinta e cinco",
            ),
            ("Chegou às 6:10.", "Chegou às seis e dez."),
            ("Custa 3,16 euros.", "Custa três vírgula dezesseis euros."),
            ("Os 3,5 milhões", "Os três vírgula cinco milhões"),
        ],
    );
}

#[test]
fn numbers_by_a_book_name() {
    check(
        "pt",
        &[
            ("João 7,5", "João sete vírgula cinco"),
            ("Jo 3,16", "Jo três vírgula dezesseis"),
            ("1 Sm 3:4", "primeiro Samuel três, quatro"),
            ("1 Rs 2:11", "primeiro Reis dois, onze"),
            ("2 Rs 2:11", "segundo Reis dois, onze"),
        ],
    );
}

#[test]
fn one_chapter_books() {
    check("pt", &[("2 João 12", "segunda João doze")]);
}

#[test]
fn first_name_books_before_a_time_marker() {
    check("pt", &[("Jo 3:16", "Jo três, dezesseis")]);
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "pt",
        &[
            (
                "25 dez. 2024",
                "vinte e cinco dezembro dois mil e vinte e quatro",
            ),
            ("seg., 6 jan.", "segunda-feira, seis janeiro."),
            ("em set. 2024", "em setembro dois mil e vinte e quatro"),
            ("sáb. 14 out.", "sábado quatorze outubro."),
        ],
    );
    unchanged("pt", &["Sex e amor.", "Mar azul.", "Ele saiu out."]);
}

#[test]
fn durations_and_more_units() {
    check(
        "pt",
        &[
            ("1 h", "uma hora"),
            ("2 h", "duas horas"),
            ("25h", "vinte e cinco horas"),
            ("1h 20min", "uma hora e vinte minutos"),
            ("90 min", "noventa minutos"),
            ("1,5 s", "um vírgula cinco segundos"),
            ("3 seg", "três segundos"),
            ("16 GB", "dezesseis gigabytes"),
            ("33 cl", "trinta e três centilitros"),
            ("1,80 m", "um vírgula oitenta metros"),
            ("0,5 l", "zero vírgula cinco litros"),
            ("2,5 m", "dois vírgula cinco metros"),
            ("1,5 h", "um vírgula cinco horas"),
            ("1,5 °C", "um vírgula cinco graus Celsius"),
            ("2,5 °C", "dois vírgula cinco graus Celsius"),
            ("1,5 milhão", "um vírgula cinco milhão"),
        ],
    );
    check("pt", &[("2h15", "duas horas e quinze")]);
}

#[test]
fn abbreviated_months_after_de() {
    check(
        "pt",
        &[("3 de ago. de 2020", "três de agosto de dois mil e vinte")],
    );
    unchanged("pt", &["Ela é de mar."]);
}

#[test]
fn a_sentence_after_a_month_joiners_and_the_first_of_an_abbreviated_month() {
    check(
        "pt",
        &[
            (
                "Fomos ao mar. 3 crianças se perderam.",
                "Fomos ao mar. três crianças se perderam.",
            ),
            (
                "Ele correu 2 h 30 min.",
                "Ele correu duas horas e trinta minutos.",
            ),
            (
                "1 h 20 min 30 s",
                "uma hora, vinte minutos e trinta segundos",
            ),
            (
                "1 de jan. de 2024",
                "primeiro de janeiro de dois mil e vinte e quatro",
            ),
            ("Perdeu 2 set.", "Perdeu dois set."),
        ],
    );
    keeps_sentences("pt", &["Fomos ao mar. 3 crianças se perderam."]);
}

#[test]
fn durations_after_a_preposition() {
    check(
        "pt",
        &[("até 2 h 30 min", "até duas horas e trinta minutos")],
    );
}

#[test]
fn amounts_mixed_numbers_signs_scores_and_ratios() {
    check(
        "pt",
        &[
            ("R$ 1,2 mi", "um vírgula dois milhões de reais"),
            ("R$ 1 mi", "um milhão de reais"),
            ("R$ 3 bi", "três bilhões de reais"),
            ("R$ 2,5k", "dois mil e quinhentos reais"),
            ("2 1/2", "dois e meio"),
            ("3 1/4", "três e um quarto"),
            ("3 × 5", "três por cinco"),
            ("3 x 5 = 15", "três vezes cinco igual a quinze"),
            ("2 x 3 m", "dois por três metros"),
            ("10 - 3 = 7", "dez menos três igual a sete"),
            ("3 < 4", "três menor que quatro"),
            ("±5", "mais ou menos cinco"),
            ("5x", "cinco vezes"),
            ("1x", "uma vez"),
            ("10x de R$ 50", "dez vezes de cinquenta reais"),
            ("×2", "vezes dois"),
            ("24/7", "vinte e quatro por sete"),
            ("50/50", "meio a meio"),
            ("venceu 3-1", "venceu três a um"),
            ("vitória 2-0", "vitória dois a zero"),
            ("proporção 16:9", "proporção dezesseis para nove"),
            ("às 16:30", "às dezesseis e trinta"),
            ("João 3:16", "João três, dezesseis"),
        ],
    );
    check(
        "pt",
        &[
            ("R$ 5 mix", "cinco reais mix"),
            ("O placar 15:30", "O placar quinze e trinta"),
            ("venceu 10:30 da manhã", "venceu dez e trinta da manhã"),
        ],
    );
    unchanged("pt", &["16:9", "3-1", "x86"]);
}

#[test]
fn times_with_seconds() {
    check(
        "pt",
        &[
            (
                "Às 13:30:45.",
                "Às treze, trinta minutos e quarenta e cinco segundos.",
            ),
            (
                "Correu em 2:05:30.",
                "Correu em duas horas, cinco minutos e trinta segundos.",
            ),
        ],
    );
    unchanged("pt", &["às 25:00:00", "12:61:00"]);
}

#[test]
fn months_with_years_quarters_and_decades() {
    check("pt", &[("T5 2024", "T5 dois mil e vinte e quatro")]);
    check(
        "pt",
        &[
            ("Em 12/2024.", "Em dezembro de dois mil e vinte e quatro."),
            ("T4 2024", "Quarto trimestre de dois mil e vinte e quatro"),
            ("Os anos 60.", "Os anos sessenta."),
            ("Aberto 9h-17h.", "Aberto nove horas a dezessete horas."),
        ],
    );
    unchanged("pt", &["13/2024", "2010-11"]);
}

#[test]
fn ratios_of_three_numbers() {
    unchanged("pt", &["adubo 10:10:10"]);
    check("pt", &[("um T3 2024", "um T3 dois mil e vinte e quatro")]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "pt",
        &[(
            "Às 13:30:45 em Lisboa.",
            "Às treze, trinta minutos e quarenta e cinco segundos em Lisboa.",
        )],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "pt",
        &[
            ("1000-001 Lisboa", "um zero zero zero, zero zero um Lisboa"),
            (
                "01310-100 São Paulo",
                "zero um três um zero, um zero zero São Paulo",
            ),
            ("CEP 01310-100", "CEP zero um três um zero, um zero zero"),
            (
                "código postal 1000-001",
                "código postal um zero zero zero, zero zero um",
            ),
            (
                "pedido nº 123456",
                "pedido número um dois três quatro cinco seis",
            ),
            ("voo TP 123", "voo TP um dois três"),
            ("portão B12", "portão B doze"),
            (
                "(11) 91234-5678",
                "um um, nove um dois três quatro, cinco seis sete oito",
            ),
            (
                "Tel. 912 345 678",
                "Telefone nove um dois, três quatro cinco, seis sete oito",
            ),
            (
                "telefone 21 123 4567",
                "telefone dois um, um dois três, quatro cinco seis sete",
            ),
            (
                "Em 2024, 12345 pessoas.",
                "Em dois mil e vinte e quatro, doze mil trezentas e quarenta e cinco pessoas.",
            ),
        ],
    );
    unchanged("pt", &["MP3 e COVID-19", "2010-11"]);
    keeps_sentences("pt", &["Telefone 912 345 678. Obrigado."]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "pt",
        &[
            (
                "A cidade conta 12345 habitantes.",
                "A cidade conta doze mil trezentos e quarenta e cinco habitantes.",
            ),
            (
                "Em (2024) 12 345 pessoas.",
                "Em (dois mil e vinte e quatro) doze mil trezentos e quarenta e cinco pessoas.",
            ),
            (
                "Pedido 123456 enviado.",
                "Pedido um dois três quatro cinco seis enviado.",
            ),
        ],
    );
}

#[test]
fn emails_links_usuarios_e_hashtags() {
    check(
        "pt",
        &[
            (
                "Escreva para joao@email.com.br.",
                "Escreva para joao arroba email ponto com ponto br.",
            ),
            (
                "ana_silva-2@mail.com",
                "ana underline silva hífen dois arroba mail ponto com",
            ),
            (
                "https://exemplo.com.br/1965",
                "exemplo ponto com ponto br barra mil novecentos e sessenta e cinco",
            ),
            ("@usuario", "arroba usuario"),
            ("#Brasil", "hashtag Brasil"),
        ],
    );
    unchanged("pt", &["C#", "eu.eu"]);
}

#[test]
fn versoes_arquivos_e_enderecos() {
    check(
        "pt",
        &[
            ("versão 2.3.1", "versão dois ponto três ponto um"),
            ("v1.2.3", "versão um ponto dois ponto três"),
            ("o arquivo nota.pdf", "o arquivo nota ponto PDF"),
            ("Av. Paulista, 1000", "avenida Paulista, mil"),
        ],
    );
    unchanged("pt", &["R. Augusta", "R. de Souza"]);
}

#[test]
fn com_e_uma_palavra() {
    unchanged("pt", &["Ele saiu.com ela"]);
}

#[test]
fn a_half_agrees_with_a_feminine_noun() {
    check(
        "pt",
        &[
            ("2 1/2 xícaras de farinha", "duas e meia xícaras de farinha"),
            ("1 1/2 hora", "uma e meia hora"),
            ("2 1/2 quilos", "dois e meio quilos"),
            ("2 1/2", "dois e meio"),
        ],
    );
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "pt",
        &[
            ("Jo. 3:16", "João três, dezesseis"),
            ("Jo 3:16", "Jo três, dezesseis"),
            ("Jn 1:17", "Jonas um, dezessete"),
            ("Rm 8:28", "Romanos oito, vinte e oito"),
            ("(Jo.3.16)", "(João três, dezesseis)"),
        ],
    );
    unchanged("pt", &["Jo.", "Rm"]);
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged("pt", &["Lucas 1,5-2", "Mateus 12,50-15"]);
    check(
        "pt",
        &[
            ("João 3,16-18", "João três, dezesseis a dezoito"),
            ("No 2 Mar. 10:30", "No dois Mar. dez e trinta"),
        ],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "pt",
        &[
            ("(I Pedro 5: 7)", "(primeira Pedro cinco, sete)"),
            (
                "(II Cor 5. 18-19)",
                "(segunda Coríntios cinco, dezoito a dezenove)",
            ),
            ("(I João 1 :9)", "(primeira João um, nove)"),
            ("(II Tim. 3)", "(segunda Timóteo três)"),
            ("às 6: 10", "às seis: dez"),
            (
                "Capítulo 5. 18 pessoas vieram.",
                "Capítulo cinco. dezoito pessoas vieram.",
            ),
            (
                "Lê João 5. 18 homens vieram.",
                "Lê João cinco. dezoito homens vieram.",
            ),
        ],
    );
    keeps_sentences(
        "pt",
        &[
            "Capítulo 5. 18 pessoas vieram.",
            "Lê João 5. 18 homens vieram.",
        ],
    );
}

#[test]
fn references_glued_or_after_a_first_name_with_a_period() {
    check("pt", &[("Jo 3.16", "Jo três, dezesseis")]);
}

#[test]
fn a_verse_of_three_digits_after_a_period() {
    check(
        "pt",
        &[("Sl 119.105.", "Salmo cento e dezenove, cento e cinco.")],
    );
}

#[test]
fn numbers_with_a_letter() {
    check(
        "pt",
        &[
            ("nº 132A", "número cento e trinta e dois A"),
            ("nº 12A ou 12B", "número doze A ou doze B"),
        ],
    );
    unchanged("pt", &["132A"]);
}
