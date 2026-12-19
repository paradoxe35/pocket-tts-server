use super::{check, keeps_sentences, unchanged};

#[test]
fn cardinals_decimals_and_thousands() {
    check(
        "en",
        &[
            ("3 books", "three books"),
            ("0", "zero"),
            ("150 runners", "one hundred fifty runners"),
            ("1,000 people", "one thousand people"),
            ("1,250,000", "one million two hundred fifty thousand"),
            ("2.5", "two point five"),
            ("3.75 seconds", "three point seven five seconds"),
            ("0.05", "zero point zero five"),
            ("1,000.5", "one thousand point five"),
            ("-4", "minus four"),
            ("−5 °C", "minus five degrees Celsius"),
            ("007", "zero zero seven"),
            (
                "1234567890123",
                "one two three four five six seven eight nine zero one two three",
            ),
            ("(42)", "(forty-two)"),
            ("“42”", "“forty-two”"),
        ],
    );
}

#[test]
fn ordinals() {
    check(
        "en",
        &[
            ("1st", "first"),
            ("2nd", "second"),
            ("3rd", "third"),
            ("4th", "fourth"),
            ("11th", "eleventh"),
            ("12th", "twelfth"),
            ("13th", "thirteenth"),
            ("21st", "twenty-first"),
            ("19th century", "nineteenth century"),
            ("101st", "one hundred first"),
        ],
    );
    unchanged("en", &["1th", "2st", "11st", "3nd"]);
}

#[test]
fn years_and_dates() {
    check(
        "en",
        &[
            ("in 1965", "in nineteen sixty-five"),
            ("in 1905", "in nineteen oh five"),
            ("in 1900", "in nineteen hundred"),
            ("in 2008", "in two thousand eight"),
            ("in 2024", "in twenty twenty-four"),
            ("in 999", "in nine hundred ninety-nine"),
            ("2100", "two thousand one hundred"),
            ("July 4, 1965", "July fourth, nineteen sixty-five"),
            ("4 July 1965", "fourth July nineteen sixty-five"),
            ("03/15/2024", "March fifteenth, twenty twenty-four"),
            ("15/03/2024", "March fifteenth, twenty twenty-four"),
            ("2024-03-15", "March fifteenth, twenty twenty-four"),
            ("04/04/2024", "April fourth, twenty twenty-four"),
            ("2010-2020", "twenty ten to twenty twenty"),
        ],
    );
    // Day and month can be swapped: left alone.
    unchanged("en", &["03/04/2024", "13/13/2024", "2024-13-45", "15/03"]);
}

#[test]
fn times() {
    check(
        "en",
        &[
            ("at 12:30", "at twelve thirty"),
            ("At 6:05", "At six oh five"),
            ("at 6:00", "at six o'clock"),
            ("at 18:00", "at eighteen hundred"),
            ("from 9:00-17:00", "from nine o'clock to seventeen hundred"),
            ("by 10:45.", "by ten forty-five."),
        ],
    );
    unchanged("en", &["at 25:00", "at 12:60", "at 3:1", "12:30:4", "13pm"]);
}

#[test]
fn chapter_and_verse_after_a_name() {
    check(
        "en",
        &[
            ("John 3:16", "John three, sixteen"),
            ("Psalm 23:1-6", "Psalm twenty-three, one to six"),
            ("1 Corinthians 13:4", "first Corinthians thirteen, four"),
            ("Genesis 1:1.", "Genesis one, one."),
        ],
    );
}

#[test]
fn ranges() {
    check(
        "en",
        &[
            ("verses 1-20", "verses one to twenty"),
            ("pages 10–12", "pages ten to twelve"),
            ("10-20%", "ten to twenty percent"),
            ("5-10 km", "five to ten kilometers"),
        ],
    );
    // Not ranges: a score, a code.
    unchanged("en", &["3-1", "COVID-19", "5-year-old", "2010-11"]);
}

#[test]
fn percentages_currencies_units() {
    check(
        "en",
        &[
            ("25%", "twenty-five percent"),
            ("2.5 %", "two point five percent"),
            ("$45.99", "forty-five dollars and ninety-nine cents"),
            ("$1", "one dollar"),
            ("$0.01", "zero dollars and one cent"),
            ("$1,000,000", "one million dollars"),
            ("$1.5 million", "one point five million dollars"),
            ("£12", "twelve pounds"),
            ("€5", "five euros"),
            ("5 €", "five euros"),
            ("100 USD", "one hundred dollars"),
            ("10,000 FCFA", "ten thousand CFA francs"),
            ("$2.5", "two point five dollars"),
            ("25°", "twenty-five degrees"),
            ("1°", "one degree"),
            ("98.6 °F", "ninety-eight point six degrees Fahrenheit"),
            ("50 km/h", "fifty kilometers per hour"),
            ("1 km", "one kilometer"),
            ("3 kg", "three kilograms"),
            ("2.5 m", "two point five meters"),
            ("100 m²", "one hundred square meters"),
            ("5ml", "five milliliters"),
        ],
    );
    unchanged("en", &["5G", "4K", "3D", "$", "100$abc"]);
}

#[test]
fn phone_numbers() {
    check(
        "en",
        &[
            (
                "555-123-4567",
                "five five five, one two three, four five six seven",
            ),
            (
                "+1 555 123 4567",
                "plus one, five five five, one two three, four five six seven",
            ),
            (
                "+44 20 7946 0958",
                "plus four four, two zero, seven nine four six, zero nine five eight",
            ),
        ],
    );
    unchanged("en", &["+5", "192.168.1.1", "10.0.0.1"]);
}

#[test]
fn symbols_and_fractions() {
    check(
        "en",
        &[
            ("1/2 cup", "one half cup"),
            ("3/4", "three quarters"),
            ("2/3", "two thirds"),
            ("½", "one half"),
            ("¾", "three quarters"),
            ("and/or", "and or"),
            ("A & B", "A and B"),
            ("2 + 2 = 4", "two plus two equals four"),
            ("#1", "number one"),
            ("~50", "about fifty"),
            ("≈ 50", "about fifty"),
            ("§ 53", "section fifty-three"),
            ("§ 53-55", "sections fifty-three to fifty-five"),
            ("§§ 1", "sections one"),
        ],
    );
    unchanged(
        "en",
        &[
            "1/5", "5/3", "a/b/c", "w/o", "AT&T", "R&D", "x = y", "a + b", "i++", "C#", "~", "km/h",
        ],
    );
}

#[test]
fn roman_numerals_in_context() {
    check(
        "en",
        &[
            ("Henry VIII", "Henry the eighth"),
            ("Pope Pius XII", "Pope Pius the twelfth"),
            ("World War II", "World War two"),
            ("chapter III", "chapter three"),
            ("Chapter IV.", "Chapter four."),
            ("XIX century", "nineteenth century"),
            ("Type II", "Type two"),
        ],
    );
    unchanged(
        "en",
        &[
            "I think",
            "part I think",
            "Malcolm X",
            "size XL",
            "Plan B",
            "the V sign",
            "MIX",
            "LCD",
            "CV",
            "Henry XL",
            "henry viii",
            "II",
        ],
    );
}

#[test]
fn abbreviations() {
    check(
        "en",
        &[
            ("Mr. Smith", "Mister Smith"),
            ("Mr Smith", "Mister Smith"),
            ("Mrs. Smith", "Missus Smith"),
            ("Ms. Smith", "Miz Smith"),
            ("Dr. Brown", "Doctor Brown"),
            ("Prof. Lee", "Professor Lee"),
            ("St. Louis", "Saint Louis"),
            ("No. 10", "number ten"),
            ("Nos. 3", "numbers three"),
            ("cats vs. dogs", "cats versus dogs"),
            ("fruit, e.g. apples", "fruit, for example apples"),
            ("one, i.e. this", "one, that is this"),
            ("apples, pears, etc. Then", "apples, pears, et cetera. Then"),
            ("apples, etc.", "apples, et cetera."),
            ("apples, etc., and", "apples, et cetera, and"),
        ],
    );
    // Without a name or number after them, or inside a word, they stay.
    unchanged(
        "en",
        &[
            "Mr. and",
            "the Dr. said",
            "No. I won't",
            "Mrsx",
            "Elm St. was",
        ],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "en",
        &[
            "Python3",
            "x86_64",
            "x86",
            "0x1F",
            "H2O",
            "1000s",
            "COVID-19",
            "/usr/lib/x86_64-linux-gnu",
            "C:\\Users\\me\\file1.txt",
            "f(42)",
            "array[3]",
            "--port=8000",
            "1920x1080",
            "5'11",
            "a1b2",
            "USA",
            "OK",
            "plain words only",
        ],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "en",
        &[
            "It costs $3.50. Then 2.5% more. Done.",
            "Born in 1965. Died in 2024!",
            "At 12:30. Read John 3:16. Pages 1-20.",
            "Apples, etc. Then pears.",
            "The 1st one. The 2nd one?",
        ],
    );
}

#[test]
fn a_capitalized_word_before_a_time() {
    check(
        "en",
        &[
            ("Meeting 9:00", "Meeting nine o'clock"),
            ("Romans 8:28", "Romans eight, twenty-eight"),
            ("Psalm 23:1-6", "Psalm twenty-three, one to six"),
            ("Baruch 3:5", "Baruch three, five"),
            ("Sirach 12:10-12", "Sirach twelve, ten to twelve"),
            ("John 3.16 gallons", "John three point one six gallons"),
        ],
    );
}

#[test]
fn capitals() {
    check(
        "en",
        &[
            (
                "NOTICE TO ALL TENANTS: THE WATER WILL BE OFF ON JULY 4.",
                "Notice to all tenants: the water will be off on July fourth.",
            ),
            (
                "BREAKING NEWS: FIRE IN THE CITY CENTRE.",
                "Breaking news: fire in the city centre.",
            ),
            ("NO PARKING. TOW AWAY ZONE!", "No parking. Tow away zone!"),
            (
                "PLEASE READ THIS EMAIL BEFORE FRIDAY.",
                "Please read this email before friday.",
            ),
            (
                "THIS AGREEMENT SHALL BE GOVERNED BY THE LAWS OF ENGLAND.",
                "This agreement shall be governed by the laws of england.",
            ),
            (
                "MR. SMITH AND I'M FINE. I DON'T KNOW.",
                "Mister Smith and I'm fine. I don't know.",
            ),
            ("YOU AND I ARE HERE.", "You and I are here."),
            ("MRS SMITH IS LATE.", "Missus Smith is late."),
            (
                "WORLD WAR II ENDED IN 1945.",
                "World war two ended in nineteen forty-five.",
            ),
            (
                "HENRY VIII HAD SIX WIVES.",
                "Henry the eighth had six wives.",
            ),
            ("CHAPTER IV: THE END", "Chapter four: the end"),
            (
                "READ JOHN 3:16 TONIGHT.",
                "Read John three, sixteen tonight.",
            ),
            (
                "THE 4TH OF JULY IS 10KM AWAY.",
                "The fourth of July is ten kilometers away.",
            ),
            (
                "THE MP3 AND THE PDFS ARE READY.",
                "The MP3 and the PDFS are ready.",
            ),
            ("the LORD of Israel", "the Lord of Israel"),
            ("the GOD of Israel", "the God of Israel"),
            ("the SAVIOUR of Israel", "the Saviour of Israel"),
            ("This is REALLY important.", "This is Really important."),
            (
                "The meeting is CANCELLED today.",
                "The meeting is Cancelled today.",
            ),
            ("O'BRIEN won the race.", "O'Brien won the race."),
            ("I'M sure.", "I'm sure."),
            (
                "I WILL WAIT FOR MARK\n10:30 TOMORROW",
                "I will wait for mark\nten thirty Tomorrow",
            ),
            (
                "Henry VIII and chapter IV.",
                "Henry the eighth and chapter four.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "The FBI and the CIA met at the UN.",
            "I read the PDFs on my iPhone at McDonald's.",
            "J. R. R. Tolkien and plan B.",
            "I have a USB key and an MP3 of COVID-19 news.",
            "Rocky and HTML",
        ],
    );
}

#[test]
fn acronyms_next_to_a_word_in_capitals() {
    check(
        "en",
        &[
            ("Read IBM RESEARCH today.", "Read IBM Research today."),
            ("I read USA TODAY every day.", "I read USA Today every day."),
            ("The FBI AGENT left.", "The FBI Agent left."),
            ("Go LA LAKERS go.", "Go LA Lakers go."),
        ],
    );
    unchanged("en", &["NATO meets EU.", "The FBI and NATO agree."]);
}

#[test]
fn acronyms_of_four_letters_stay_in_capitals() {
    check(
        "en",
        &[
            ("the UNICEF fund", "the Unicef fund"),
            ("the SAVIOUR of Israel", "the Saviour of Israel"),
            ("STRENGTH AND HONOR", "Strength and honor"),
            ("the WORLD is big", "the World is big"),
        ],
    );
    unchanged(
        "en",
        &["the OECD report and the UNHCR camp", "the NATO summit"],
    );
}

#[test]
fn short_sentences_in_capitals() {
    check(
        "en",
        &[
            ("NO WAY.", "No way."),
            ("I AM.", "I am."),
            ("THE END. FIN.", "The end. FIN."),
        ],
    );
    unchanged(
        "en",
        &[
            "FBI, CIA AND NSA.",
            "IBM PC.",
            "THE FBI IS HERE.",
            "AT&T",
            "I saw AT&T",
        ],
    );
}

#[test]
fn initials_and_titles_do_not_end_a_sentence_in_capitals() {
    check(
        "en",
        &[
            ("THE U.S.A. IS BIG.", "The U.S.A. is big."),
            ("DR. WHO IS BACK.", "Doctor Who is back."),
            ("J. R. R. TOLKIEN WROTE IT.", "J. R. R. Tolkien wrote it."),
            ("PLAN B. THEN WE WAIT.", "Plan B. Then we wait."),
        ],
    );
}

#[test]
fn words_by_a_number_in_capitals() {
    check(
        "en",
        &[
            ("READ GEN 1:1 TONIGHT.", "Read Genesis one, one tonight."),
            (
                "READ 1 COR 13:4 TONIGHT.",
                "Read first Corinthians thirteen, four tonight.",
            ),
            ("I MAY GO TOMORROW.", "I may go tomorrow."),
            (
                "COUNT THE NUMBERS 1 TO 10.",
                "Count the numbers one to ten.",
            ),
            (
                "THE 4TH OF JULY IS 10KM AWAY.",
                "The fourth of July is ten kilometers away.",
            ),
            ("THE TRAIN LEAVES AT 10 AM.", "The train leaves at ten AM."),
            ("THE TRAIN LEAVES AT 10 PM.", "The train leaves at ten PM."),
        ],
    );
}

#[test]
fn words_of_roman_numeral_letters_in_capitals() {
    check(
        "en",
        &[
            (
                "LIVID AND VIVID, a CIVIC duty",
                "Livid and vivid, a civic duty",
            ),
            ("a CIVIC duty", "a Civic duty"),
            (
                "POPE JOHN PAUL II VISITED POLAND.",
                "Pope john Paul the second visited poland.",
            ),
        ],
    );
}

#[test]
fn names_and_links_in_capitals() {
    check(
        "en",
        &[
            ("I flew to İSTANBUL today.", "I flew to Istanbul today."),
            (
                "O'BRIEN AND MCDONALD ARE HERE.",
                "O'Brien and mcdonald are here.",
            ),
            ("kama ǄEMAL sana", "kama ǅemal sana"),
        ],
    );
}

#[test]
fn sentence_ends_and_times_in_capitals() {
    check(
        "en",
        &[
            (
                "I said no. THEN I LEFT THE BUILDING.",
                "I said no. Then I left the building.",
            ),
            ("He said no. ABSOLUTELY NOT.", "He said no. Absolutely not."),
            (
                "THE TRAIN LEAVES AT 3:30 TODAY.",
                "The train leaves at three thirty today.",
            ),
            (
                "READ BARUCH 3:5 TONIGHT.",
                "Read Baruch three, five tonight.",
            ),
            ("SEE YOU IN MARCH.", "See you in march."),
        ],
    );
    unchanged("en", &["Status: OK. ETA: ASAP."]);
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "en",
        &[
            (
                "Please remember that THE OFFICE WILL BE CLOSED ON MONDAY, so plan ahead.",
                "Please remember that the office will be closed on monday, so plan ahead.",
            ),
            (
                "He said I WILL BE THERE AT 10:30 tomorrow.",
                "He said I will be there at ten thirty tomorrow.",
            ),
            (
                "he said: THE FBI AND THE POLICE ARE HERE, fine.",
                "he said: the FBI and the police are here, fine.",
            ),
            (
                "It was MR. SMITH AND HIS WIFE, they said.",
                "It was Mister Smith and his wife, they said.",
            ),
            (
                "I was VERY ANGRY when I saw the bill.",
                "I was very angry when I saw the bill.",
            ),
            (
                "The NATO SUMMIT starts today.",
                "The nato summit starts today.",
            ),
            (
                "The NATO TROOPS arrived at dawn.",
                "The nato troops arrived at dawn.",
            ),
            (
                "Just STOP IT NOW, before somebody gets hurt.",
                "Just stop it now, before somebody gets hurt.",
            ),
            (
                "I was SO ANGRY when I saw what he had done.",
                "I was so angry when I saw what he had done.",
            ),
            (
                "Please press CTRL+ALT+DELETE to restart the computer.",
                "Please press CTRL+ALT+Delete to restart the computer.",
            ),
            (
                "Please read the README.MD AND LICENSE files before you start.",
                "Please read the Readme.MD AND License files before you start.",
            ),
            (
                "Please use KEY=VALUE PAIRS in the file.",
                "Please use KEY=value pairs in the file.",
            ),
            (
                "Please use TRUE/FALSE values in the file.",
                "Please use TRUE False values in the file.",
            ),
            (
                "It was the GREAT (BIG) OLD house.",
                "It was the great (big) old house.",
            ),
            (
                "This is NOT ACCEPTABLE for anyone.",
                "This is not acceptable for anyone.",
            ),
            (
                "The meeting has been CANCELLED.",
                "The meeting has been Cancelled.",
            ),
            (
                "They said THE US ECONOMY GREW again this year.",
                "They said the us economy grew again this year.",
            ),
            (
                "She said NOT FOR ME, thank you.",
                "She said not for me, thank you.",
            ),
            (
                "Talks between the US AND THE UK resumed.",
                "Talks between the us and the UK resumed.",
            ),
            ("The USA OR EU will decide.", "The USA or EU will decide."),
            ("Press OK OR ESC now.", "Press OK or ESC now."),
            ("Turn the AC ON NOW please.", "Turn the AC on now please."),
            (
                "The US ARMY AND NAVY met at the base.",
                "The us army and navy met at the base.",
            ),
            (
                "The UN BASE IN IRAQ was closed.",
                "The UN base in iraq was closed.",
            ),
            (
                "Use the OS API WITH CARE in your code.",
                "Use the OS API with care in your code.",
            ),
            (
                "Then the UK AND USA TEAM won.",
                "Then the UK and USA team won.",
            ),
            (
                "Then the EU AND UK DEAL was signed.",
                "Then the EU and UK deal was signed.",
            ),
            (
                "Press ESC THEN QUIT to leave.",
                "Press ESC then quit to leave.",
            ),
            (
                "It was AN OK DEAL for both of them.",
                "It was an OK deal for both of them.",
            ),
            (
                "Please call THE IT TEAM TODAY about it.",
                "Please call the it team today about it.",
            ),
            (
                "He said TELL US THE TRUTH now.",
                "He said tell us the truth now.",
            ),
            (
                "She shouted I WANT IT NOW and left.",
                "She shouted I want it now and left.",
            ),
            (
                "He said NO ONE IS OLD ENOUGH, SO GO HOME NOW, and left.",
                "He said no one is old enough, so go home now, and left.",
            ),
            (
                "She said USE YOUR OWN CAR AT THE END, OH WELL, and smiled.",
                "She said use your own car at the end, oh well, and smiled.",
            ),
            (
                "They said THE AIR IS COLD, THE ICE IS THIN, ACT NOW, and ran.",
                "They said the air is cold, the ice is thin, act now, and ran.",
            ),
            (
                "He was AN ACE PILOT AFTER ALL, they said.",
                "He was an ace pilot after all, they said.",
            ),
            (
                "Please check THE PA SYSTEM NOW before the show.",
                "Please check the pa system now before the show.",
            ),
        ],
    );
    unchanged("en", &["We met the FBI, CIA AND NSA yesterday."]);
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "en",
        &[
            (
                "He saw the Godhead as ONE God.",
                "He saw the Godhead as one God.",
            ),
            (
                "These three are NOT three aspects.",
                "These three are not three aspects.",
            ),
            (
                "That ONE GOD was manifested in flesh.",
                "That one God was manifested in flesh.",
            ),
            ("Jesus said: I AM He.", "Jesus said: I am He."),
            ("NO, he said.", "No, he said."),
            ("the LORD is my shepherd", "the Lord is my shepherd"),
            ("I MAY go tomorrow.", "I may go tomorrow."),
            ("Then I was ILL for a week.", "Then I was ill for a week."),
            (
                "It was AD 70 in Jerusalem.",
                "It was AD seventy in Jerusalem.",
            ),
            ("Write to US TOO, please.", "Write to us too, please."),
            ("IT IS finished, he said.", "It is finished, he said."),
            ("OR NOT, he said.", "Or not, he said."),
            (
                "Read ACTS 2:38 tonight.",
                "Read Acts two, thirty-eight tonight.",
            ),
            (
                "It was on MAY 5 at 9 AM.",
                "It was on May fifth at nine AM.",
            ),
            ("He ran 10 KM in the rain.", "He ran ten KM in the rain."),
            (
                "In CHAPTER IV, LOUIS XIV read II Timothy.",
                "In chapter four, Louis the fourteenth read II Timothy.",
            ),
            (
                "I saw AT&T and TRUE/FALSE values.",
                "I saw AT&T and TRUE False values.",
            ),
            ("THE LORD IS MY SHEPHERD.", "The lord is my shepherd."),
            (
                "Was it IN 1990 or not?",
                "Was it in nineteen ninety or not?",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "The US economy grew.",
            "The IT department called.",
            "The WHO said so.",
            "Take him to the OR now.",
            "Turn on the PA now.",
            "Show your ID at the door.",
            "The UPS van is late.",
            "The UE, the ONU and the USA met.",
            "Press ESC to leave.",
            "NATO and the CEO of the FBI met the UK, the EU and the BBC.",
        ],
    );
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "en",
        &[
            (
                "God was manifested in ONE MEMBER, our Lord.",
                "God was manifested in one member, our Lord.",
            ),
            (
                "That didn't make Him ANOTHER GOD.",
                "That didn't make Him another God.",
            ),
            ("The UK GOVERNMENT said so.", "The UK Government said so."),
            ("The US ARMY left.", "The us army left."),
            ("The IT DEPARTMENT called.", "The it department called."),
            ("The NATO TROOPS arrived.", "The nato troops arrived."),
            ("Read IBM RESEARCH today.", "Read IBM Research today."),
        ],
    );
}

#[test]
fn acronyms_and_contractions_in_capitals() {
    check(
        "en",
        &[
            ("I DON'T know.", "I don't know."),
            ("I CAN'T go.", "I can't go."),
            ("He DIDN'T come.", "He didn't come."),
            ("It WASN'T me.", "It wasn't me."),
            ("THEY'LL come back.", "They'll come back."),
            ("I DON’T know.", "I don’t know."),
            ("I DON‘T know.", "I don‘t know."),
            (
                "He said ‘NO WAY’ loudly to them.",
                "He said ‘no way’ loudly to them.",
            ),
            ("IT'S here.", "It's here."),
            ("O'BRIEN won the race.", "O'Brien won the race."),
        ],
    );
    unchanged(
        "en",
        &[
            "The US IT budget grew.",
            "The WHO IT team met.",
            "Boston, MA is cold.",
            "He has an MA degree.",
            "She took the SAT twice.",
        ],
    );
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "en",
        &[
            (
                "as it says in MAL. 4:6 today.",
                "as it says in Malachi four, six today.",
            ),
            (
                "Read ROM. 8:3 tonight.",
                "Read Romans eight, three tonight.",
            ),
            ("Read JOB 1:1 tonight.", "Read Job one, one tonight."),
            (
                "The train leaves AT 10:30 today.",
                "The train leaves at ten thirty today.",
            ),
            (
                "Read GEN. 1:1 and HEB. 13:8 tonight.",
                "Read Genesis one, one and Hebrews thirteen, eight tonight.",
            ),
            (
                "Read PS. 23:1 and EPH. 2:8-9 tonight.",
                "Read Psalm twenty-three, one and Ephesians two, eight to nine tonight.",
            ),
            (
                "The USA 3:2 win was great.",
                "The USA three to two win was great.",
            ),
            (
                "A screen in HD 16:9 format.",
                "A screen in HD sixteen to nine format.",
            ),
            (
                "Call the FBI. 3:15 is the deadline.",
                "Call the FBI. three fifteen is the deadline.",
            ),
        ],
    );
}

#[test]
fn short_sentences_of_common_words_in_capitals() {
    check(
        "en",
        &[
            ("Done. I AM HERE. Really.", "Done. I am here. Really."),
            ("Done. NO WAY. Really.", "Done. No way. Really."),
            (
                "He asked me. WHY? Nobody knew.",
                "He asked me. Why? Nobody knew.",
            ),
            (
                "THEN WHY DIDN'T THEY KEEP IT THAT WAY? He asked.",
                "Then why didn't they keep it that way? He asked.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "Status: OK. ETA: ASAP.",
            "NATO meets EU.",
            "They came back. US. Nobody else.",
            "It broke. IBM PC. It works now.",
            "They met. FBI, CIA AND NSA. Then they left.",
        ],
    );
}

#[test]
fn bible_references() {
    check(
        "en",
        &[
            ("I John 5:18", "first John five, eighteen"),
            ("II Peter 1:20", "second Peter one, twenty"),
            ("1 John 5:18; 6:10", "first John five, eighteen; six, ten"),
            (
                "John 3:16-18; 4:1",
                "John three, sixteen to eighteen; four, one",
            ),
            ("1 Jn 5:18", "first John five, eighteen"),
            ("3 John 4", "third John four"),
            ("1 Cor 13:4-7", "first Corinthians thirteen, four to seven"),
            (
                "Rom. 8:28, 31, 35",
                "Romans eight, twenty-eight, thirty-one, thirty-five",
            ),
            ("John 3:16a", "John three, sixteen"),
            ("He came at 6:10.", "He came at six ten."),
            (
                "Meet at 6:10; leave at 7:20.",
                "Meet at six ten; leave at seven twenty.",
            ),
            ("I Mark 3 pages.", "I Mark three pages."),
            ("I John 3", "I John three"),
            (
                "It costs 3.16 dollars.",
                "It costs three point one six dollars.",
            ),
            ("World War II ended.", "World War two ended."),
        ],
    );
    unchanged("en", &["I John went home.", "John 3,16"]);
}

#[test]
fn numbers_and_times_by_a_book_name() {
    check(
        "en",
        &[
            (
                "Schedule: Dan 9:30, Sam 10:15, Phil 11:45.",
                "Schedule: Dan nine, thirty, Sam ten, fifteen, Phil eleven, forty-five.",
            ),
            ("Ask Phil 6:30 tomorrow.", "Ask Phil six, thirty tomorrow."),
            (
                "Tim 8:15 and Pat 9:00.",
                "Tim eight, fifteen and Pat nine o'clock.",
            ),
            ("DAN 6:10 TONIGHT.", "Dan six, ten tonight."),
            (
                "1. John 3:16 shows love.",
                "one. John three, sixteen shows love.",
            ),
            (
                "I. John 3:16: God so loved.",
                "I. John three, sixteen: God so loved.",
            ),
            (
                "Points: 1. Romans 8:28 2. John 3:16",
                "Points: one. Romans eight, twenty-eight two. John three, sixteen",
            ),
            (
                "John 3:16, 99999999999999999999999",
                "John three, sixteen, nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine",
            ),
            (
                "There were 3 Kings 2 days ago.",
                "There were three Kings two days ago.",
            ),
            (
                "Read Gen 1:1-2:3; Ex 3:14",
                "Read Genesis one, one to two, three; Exodus three, fourteen",
            ),
            ("Dan. 9:27", "Daniel nine, twenty-seven"),
            ("Phil. 4:13", "Philippians four, thirteen"),
            ("1 Tim 3:16", "first Timothy three, sixteen"),
        ],
    );
}

#[test]
fn numbered_books_need_a_book() {
    check(
        "en",
        &[
            (
                "The meeting is on 1 Mar 10:30 in room 4.",
                "The meeting is on one Mar ten thirty in room four.",
            ),
            (
                "Deadline 2 Mar 9:00 sharp.",
                "Deadline two Mar nine o'clock sharp.",
            ),
            ("Week 2 Th 9:30 lab.", "Week two Th nine thirty lab."),
            ("I Am 6:10 ready.", "I Am six ten ready."),
            ("Matt 5:10", "Matt five, ten"),
            ("Matt. 5:10", "Matthew five, ten"),
            ("2 John 12", "second John twelve"),
            ("III John 4", "third John four"),
            ("1 John 4 times", "one John four times"),
        ],
    );
}

#[test]
fn first_name_books_before_a_time_marker() {
    check(
        "en",
        &[
            ("Phil 4:13", "Phil four, thirteen"),
            ("Matt 6:33", "Matt six, thirty-three"),
            ("Josh 24:15", "Josh twenty-four, fifteen"),
            ("Phil 6:30 pm", "Phil six thirty PM"),
            ("Phil 6:30 p.m. today", "Phil six thirty p.m. today"),
            ("Phil 6:30 o'clock", "Phil six thirty o'clock"),
            ("Phil 6:30 o’clock", "Phil six thirty o’clock"),
            ("Phil 6:30 p.m", "Phil six thirty p.m"),
            ("Phil 6:30 p.m today", "Phil six thirty p.m today"),
            ("Phil 6:30 P.M", "Phil six thirty P.M"),
            ("Phil 6:30 A.M.", "Phil six thirty A.M."),
            ("Dan 9:00", "Dan nine o'clock"),
            (
                "I invited 2 John 3 times.",
                "I invited two John three times.",
            ),
            ("2 John 3 people", "two John three people"),
            ("Read 3 John 4.", "Read third John four."),
            (
                "3 John 5-8; then pray.",
                "third John five to eight; then pray.",
            ),
        ],
    );
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "en",
        &[
            ("Dec. 25, 2024", "December twenty-fifth, twenty twenty-four"),
            ("Dec 25, 2024", "December twenty-fifth, twenty twenty-four"),
            ("25 Dec 2024", "twenty-fifth December twenty twenty-four"),
            ("Mon, Jan 6", "Monday, January sixth"),
            ("Sun, Jan 6.", "Sunday, January sixth."),
            (
                "Thurs. Sept. 11, 2001",
                "Thursday September eleventh, two thousand one",
            ),
            ("on Jan 1st, 2024", "on January first, twenty twenty-four"),
            ("Jan 6", "January sixth"),
            ("since Jan 2024", "since January twenty twenty-four"),
            ("born on 6 Jan. Then", "born on sixth January. Then"),
            ("born on 6 Jan.", "born on sixth January."),
            (
                "Oct. 3, 2024 or Nov. 4",
                "October third, twenty twenty-four or November fourth",
            ),
        ],
    );
    check(
        "en",
        &[
            ("Jan 6 times", "Jan six times"),
            ("Sun 6", "Sun six"),
            ("Wed 6 people", "Wed six people"),
            ("Mar 3 days", "Mar three days"),
        ],
    );
    unchanged(
        "en",
        &[
            "Jan went home.",
            "Mar is my friend.",
            "The Sun is hot.",
            "Sat on the mat.",
            "Dec",
            "Jan, Mar and Sun.",
        ],
    );
    keeps_sentences(
        "en",
        &[
            "Born on 6 Jan. Then he left.",
            "It was on Dec 25. Then 2024.",
        ],
    );
}

#[test]
fn durations() {
    check(
        "en",
        &[
            ("1.5 s", "one point five seconds"),
            ("1 min 30 s", "one minute thirty seconds"),
            ("90 min", "ninety minutes"),
            ("1 min", "one minute"),
            ("3 hrs", "three hours"),
            ("1 hr", "one hour"),
            ("2 h", "two hours"),
            ("1.5 hrs", "one point five hours"),
            ("30 secs", "thirty seconds"),
            ("200 ms", "two hundred milliseconds"),
            ("1h 20min", "one hour twenty minutes"),
            ("1 h 20 min", "one hour twenty minutes"),
            ("1h20m30s", "one hour twenty minutes thirty seconds"),
            ("2 hrs 15 mins", "two hours fifteen minutes"),
            ("1h30m", "one hour thirty minutes"),
        ],
    );
    check(
        "en",
        &[
            ("at 6:30", "at six thirty"),
            ("5 m", "five meters"),
            ("2 min 30", "two minutes thirty"),
            ("20min 1h", "twenty minutes one hour"),
        ],
    );
    // Seconds that may be a decade, a time after "at", and minutes of one digit stay.
    unchanged(
        "en",
        &[
            "wait 30s",
            "the 1965s",
            "at 2h30",
            "2h30",
            "Doors open 7h30.",
            "2h3",
            "45s",
            "1m30s",
        ],
    );
}

#[test]
fn more_units() {
    check(
        "en",
        &[
            ("6 ft", "six feet"),
            ("1 ft", "one foot"),
            ("6 ft 2 in", "six feet two inches"),
            ("6 ft 2 in.", "six feet two inches."),
            ("5 lb", "five pounds"),
            ("1 lb", "one pound"),
            ("10 lbs", "ten pounds"),
            ("8 oz", "eight ounces"),
            ("30 mpg", "thirty miles per gallon"),
            ("65 mph", "sixty-five miles per hour"),
            ("5 mi away", "five miles away"),
            ("500 sq ft", "five hundred square feet"),
            ("1 sq mi", "one square mile"),
            ("16 GB", "sixteen gigabytes"),
            ("16GB", "sixteen gigabytes"),
            ("512 MB", "five hundred twelve megabytes"),
            ("2 TB", "two terabytes"),
            ("64 KB", "sixty-four kilobytes"),
            ("3.2 GHz", "three point two gigahertz"),
            ("100 MHz", "one hundred megahertz"),
            ("2 l", "two liters"),
            ("33 cl", "thirty-three centiliters"),
            ("1.5 million", "one point five million"),
            ("1.0 m", "one point zero meters"),
        ],
    );
    // "in" before a word is the preposition; French symbols are no English units.
    check(
        "en",
        &[
            ("3 in the box", "three in the box"),
            ("2 in 10 people", "two in ten people"),
            ("3, 2, 1 Go!", "three, two, one Go!"),
            (
                "John 3:16 in the beginning",
                "John three, sixteen in the beginning",
            ),
            ("John 3:16 in.", "John three, sixteen in."),
        ],
    );
}

#[test]
fn abbreviated_months_and_units_in_capitals() {
    check(
        "en",
        &[
            (
                "ON DEC. 25, 2024 WE MET.",
                "On December twenty-fifth, twenty twenty-four we met.",
            ),
            (
                "WE MET ON 25 DEC 2024.",
                "We met on twenty-fifth December twenty twenty-four.",
            ),
            ("I HAVE 16 GB OF RAM.", "I have sixteen gigabytes of ram."),
            ("IT TOOK 90 MIN.", "It took ninety minutes."),
            ("THE BOX IS 3 IN WIDE.", "The box is three in wide."),
        ],
    );
}

#[test]
fn a_sentence_after_a_month_and_units_that_are_words() {
    check(
        "en",
        &[
            (
                "I spoke with Jan. 3 of us agreed.",
                "I spoke with Jan. three of us agreed.",
            ),
            ("On 5 Dec we met.", "On fifth December we met."),
            ("On 5 Dec. we met.", "On fifth December we met."),
            ("put 3 in. of water", "put three in. of water"),
            ("The goalie let 4 in.", "The goalie let four in."),
            (
                "They let 2 in, then scored.",
                "They let two in, then scored.",
            ),
            ("He let 3 in!", "He let three in!"),
            ("5 ft. 11 in.", "five feet. eleven inches."),
            ("a 2,000 sq ft. house", "a two thousand square feet house"),
            (
                "He waited 5 min. then left.",
                "He waited five minutes then left.",
            ),
            (
                "It took 5 min. Then he left.",
                "It took five minutes. Then he left.",
            ),
            ("It took 3 h.", "It took three hours."),
            ("100 m 10 s", "one hundred meters ten s"),
            (
                "He ran the 100 m 9 s flat.",
                "He ran the one hundred meters nine s flat.",
            ),
            ("He wore a size 10 L.", "He wore a size ten L."),
            ("Grade 5 L", "Grade five L"),
            ("The 2 s were silent", "The two s were silent"),
            ("page 5 s", "page five s"),
            ("In the 1920 s", "In the nineteen twenty s"),
        ],
    );
    unchanged("en", &["at 11h", "from 9h30 to 11h"]);
    keeps_sentences(
        "en",
        &[
            "I spoke with Jan. 3 of us agreed.",
            "It took 5 min. Then he left.",
        ],
    );
}

#[test]
fn a_sentence_after_a_day_and_month_or_a_unit() {
    check(
        "en",
        &[
            (
                "He left on 5 Dec. 3 people stayed.",
                "He left on five Dec. three people stayed.",
            ),
            (
                "He left on 5 Dec. 2 days later he came back.",
                "He left on five Dec. two days later he came back.",
            ),
            (
                "He left on 5 Dec. 2024 was cold.",
                "He left on fifth December twenty twenty-four was cold.",
            ),
            (
                "He ran 3 km. i was tired.",
                "He ran three kilometers. i was tired.",
            ),
            (
                "It weighs 3 kg. www.example.com",
                "It weighs three kilograms. w w w dot example dot com",
            ),
            (
                "Speed: 60 mph. after that",
                "Speed: sixty miles per hour. after that",
            ),
            ("It is 3 ft. long", "It is three feet long"),
            ("at 2 h 30 min", "at two hours thirty minutes"),
        ],
    );
    keeps_sentences(
        "en",
        &[
            "He left on 5 Dec. 3 people stayed.",
            "He ran 3 km. i was tired.",
        ],
    );
}

#[test]
fn durations_after_a_preposition() {
    check(
        "en",
        &[
            (
                "After 1 h 20 min he stopped.",
                "After one hour twenty minutes he stopped.",
            ),
            ("From 2 h 30 min on", "From two hours thirty minutes on"),
            ("until 1 h 5 min", "until one hour five minutes"),
        ],
    );
}

#[test]
fn amounts_with_a_scale_symbol_a_code_or_a_range() {
    check(
        "en",
        &[
            ("$1.2M", "one point two million dollars"),
            ("$3B", "three billion dollars"),
            ("£5m", "five million pounds"),
            ("$2bn.", "two billion dollars."),
            ("$5 bn", "five billion dollars"),
            ("$1T", "one trillion dollars"),
            ("€2.5k", "two thousand five hundred euros"),
            ("$10K", "ten thousand dollars"),
            ("5M €", "five million euros"),
            ("$5-10", "five to ten dollars"),
            ("$5-$10", "five to ten dollars"),
            ("$1-2 million", "one to two million dollars"),
            ("$5–10M", "five to ten million dollars"),
            ("USD 100", "one hundred dollars"),
            ("EUR 1,000.50", "one thousand euros and fifty cents"),
            ("GBP 20.", "twenty pounds."),
            ("1,99 €", "one euro and ninety-nine cents"),
            ("€1,99", "one euro and ninety-nine cents"),
            ("$1,999", "one thousand nine hundred ninety-nine dollars"),
            (
                "It cost $1.5 million.",
                "It cost one point five million dollars.",
            ),
        ],
    );
    check(
        "en",
        &[
            ("$5 M. Dupont", "five dollars M. Dupont"),
            ("$5 b", "five dollars b"),
            ("5m away", "five meters away"),
            ("1,99 people", "1,99 people"),
        ],
    );
    unchanged(
        "en",
        &[
            "$5Mx",
            "$1,9",
            "USD",
            "USD100",
            "the USD rate",
            "1,99",
            "$1.2.3M",
        ],
    );
    keeps_sentences("en", &["It cost $2bn. Then $5M. Then 1,99 €. Done."]);
}

#[test]
fn mixed_numbers() {
    check(
        "en",
        &[
            ("2 1/2", "two and a half"),
            ("1 1/2 cups", "one and a half cups"),
            ("3 1/4", "three and a quarter"),
            ("3 3/4 miles", "three and three quarters miles"),
            ("2 1/3", "two and a third"),
            ("2 2/3.", "two and two thirds."),
            ("2½", "two and a half"),
            ("2 ½", "two and a half"),
            ("10¾", "ten and three quarters"),
            ("1/2", "one half"),
            ("3/4", "three quarters"),
        ],
    );
    check(
        "en",
        &[
            ("1 1/5", "one 1/5"),
            ("2 cups 1/2", "two cups one half"),
            ("2 1/2/3", "two 1/2/3"),
        ],
    );
    unchanged("en", &["21/2", "12/25", "03/04/2024", "1/2/3"]);
}

#[test]
fn signs_between_numbers_and_multipliers() {
    check(
        "en",
        &[
            ("3 × 5", "three by five"),
            ("3 x 5", "three by five"),
            ("1920 x 1080", "nineteen twenty by one thousand eighty"),
            ("a 3 x 3 grid", "a three by three grid"),
            ("3 x 5 = 15", "three times five equals fifteen"),
            ("2 + 3 × 4", "two plus three times four"),
            ("5 * 3", "five times three"),
            ("page 5 x 3", "page five by three"),
            ("a 2 x 3 m rug", "a two by three meters rug"),
            ("2 x 3 x 4 cm", "two by three by four centimeters"),
            ("10 - 3 = 7", "ten minus three equals seven"),
            ("2 + 5 - 3", "two plus five minus three"),
            ("10 − 3", "ten minus three"),
            ("3 < 4", "three is less than four"),
            ("3 > 2", "three is greater than two"),
            ("3 ≤ 4", "three is less than or equal to four"),
            ("4 ≥ 3", "four is greater than or equal to three"),
            ("3 ≠ 4", "three is not equal to four"),
            ("±5", "plus or minus five"),
            ("± 5%", "plus or minus five percent"),
            ("5 ± 0.2", "five plus or minus zero point two"),
            ("5x", "five times"),
            ("1x a day", "one time a day"),
            ("1.5x faster", "one point five times faster"),
            ("10×.", "ten times."),
            ("×2", "times two"),
            ("×1.5 speed", "times one point five speed"),
        ],
    );
    check(
        "en",
        &[
            ("10 - 3", "ten - three"),
            ("10 - 20 people", "ten - twenty people"),
            ("It was 3 - 2.", "It was three - two."),
            ("9:00 - 17:00", "nine o'clock - seventeen hundred"),
            ("A 4 - 4 - 2 formation.", "A four - four - two formation."),
            ("Count 1 - 2 - 3 go.", "Count one - two - three go."),
            ("Pages 10 - 20 - 30.", "Pages ten - twenty - thirty."),
            (
                "Call 555 - 123 - 4567.",
                "Call five hundred fifty-five - one hundred twenty-three - four thousand five \
                 hundred sixty-seven.",
            ),
            ("Malcolm X 3 times", "Malcolm X three times"),
            ("x = 5", "x = five"),
            ("x < 5", "x < five"),
        ],
    );
    unchanged(
        "en",
        &[
            "x86",
            "x64",
            "x16",
            "x2",
            "x10",
            "x1.5",
            "X2",
            "4x4",
            "2x2",
            "10X",
            "0x1F",
            "a x b",
            "a < b",
            "<5",
            "x",
            "well-known",
            "e-mail",
            "a - b",
            "Let x1 and x2 be the roots.",
            "Use the x3 model.",
            "The Nikon x7 camera.",
        ],
    );
    keeps_sentences("en", &["It is 5x. Then ×2. Then 3 × 5. Done."]);
}

#[test]
fn fixed_expressions_and_decimals_without_a_zero() {
    check(
        "en",
        &[
            ("24/7", "twenty-four seven"),
            ("open 24/7.", "open twenty-four seven."),
            ("a 50/50 chance", "a fifty-fifty chance"),
            (".5", "point five"),
            (".5.", "point five."),
            (".5 km", "point five kilometers"),
            (".5%", "point five percent"),
            ("(.75)", "(point seven five)"),
            ("0.5", "zero point five"),
        ],
    );
    unchanged(
        "en",
        &[
            "24/7/365",
            "$50/50",
            ".NET",
            "end...5",
            "file.5",
            ".5.1",
            "...",
            "a.5",
            ".22 caliber",
            "a .500 average",
            "a .5 rate",
        ],
    );
    keeps_sentences("en", &["It is open 24/7. Then .5 more. Done."]);
}

#[test]
fn scores_and_ratios() {
    check(
        "en",
        &[
            ("won 3-1", "won three to one"),
            ("He won 6-4, 6-3.", "He won six to four, six to three."),
            (
                "He won 6-4, 6-3, 7-5 today.",
                "He won six to four, six to three, 7-5 today.",
            ),
            ("a 3-1 win", "a three to one win"),
            ("a 2–0 victory", "a two to zero victory"),
            ("scored 2-2", "scored two to two"),
            ("lost 1-3", "lost one to three"),
            ("The 2 - 1 lead", "The two to one lead"),
            ("beat them 102-99", "beat them 102-99"),
            ("beat 102-99", "beat one hundred two to ninety-nine"),
            ("aspect ratio 16:9", "aspect ratio sixteen to nine"),
            ("2:1 odds", "two to one odds"),
            ("a ratio of 3:1", "a ratio of three to one"),
            ("odds 2:1.", "odds two to one."),
            ("a 16:9 format", "a sixteen to nine format"),
            ("lost 10-15 pounds", "lost ten to fifteen pounds"),
        ],
    );
    check(
        "en",
        &[
            ("won the game 3-1", "won the game 3-1"),
            ("They won 3-1 at home.", "They won 3-1 at home."),
            ("Score 3:30 pm today", "Score three thirty PM today"),
            ("They won 21:19", "They won twenty-one to nineteen"),
            ("They won 21:19 pm", "They won twenty-one nineteen pm"),
            ("ratio 12:30", "ratio twelve to thirty"),
            ("ratio 12:30 pm", "ratio twelve thirty PM"),
            ("They won 12:10", "They won twelve to ten"),
            ("They won 1:30", "They won one thirty"),
            ("They won 10:05", "They won ten oh five"),
            (
                "He lost 1:30 on the climb.",
                "He lost one thirty on the climb.",
            ),
            (
                "She lost 2:15 to the leader.",
                "She lost two fifteen to the leader.",
            ),
            (
                "Lewis led 1:23 with laps left.",
                "Lewis led one twenty-three with laps left.",
            ),
            (
                "She beat 2:05 in the marathon.",
                "She beat two oh five in the marathon.",
            ),
            ("A 1:50 scale model", "A one to fifty scale model"),
            ("a ratio of 1:20", "a ratio of one to twenty"),
            ("a ratio of 3:10", "a ratio of three to ten"),
            ("The odds 10:11", "The odds ten to eleven"),
            ("$5 bn., he said", "five billion dollars, he said"),
            ("Lead 9:30 a.m.", "Lead nine thirty a.m."),
            ("at 16:30 ratio", "at sixteen thirty ratio"),
            ("Mark 3:1 win", "Mark three, one win"),
            ("John 3:16", "John three, sixteen"),
            ("at 12:30", "at twelve thirty"),
            ("10-20 people", "ten to twenty people"),
            (
                "In 2020 1/3 of adults smoked.",
                "In twenty twenty one third of adults smoked.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "16:9",
            "2:1",
            "a 16:9 screen",
            "Score: 3-1",
            "won 3-1-2",
            "won 3-1x",
        ],
    );
    keeps_sentences("en", &["They won 3-1. The odds were 2:1 odds. Done."]);
}

#[test]
fn times_with_seconds() {
    check(
        "en",
        &[
            ("at 1:30:45", "at one thirty and forty-five seconds"),
            ("at 13:30:00", "at thirteen thirty"),
            ("at 6:00:05", "at six o'clock and five seconds"),
            (
                "He ran it in 1:30:45.",
                "He ran it in one hour thirty minutes forty-five seconds.",
            ),
            (
                "The video is 1:02:33 long.",
                "The video is one hour two minutes thirty-three seconds long.",
            ),
            ("It took 0:00:05.", "It took five seconds."),
            ("It took 2:00:00.", "It took two hours."),
            ("12:30:45", "twelve thirty and forty-five seconds"),
            ("They won 21:19", "They won twenty-one to nineteen"),
            ("aspect ratio 16:9", "aspect ratio sixteen to nine"),
        ],
    );
    unchanged(
        "en",
        &[
            "at 25:00:00",
            "12:61:00",
            "12:30:61",
            "12:30:456",
            "1:30:45:10",
            "John 1:30:45",
            "ratio 1:10:20",
            "a ratio of 1:30:45",
        ],
    );
    keeps_sentences("en", &["He ran it in 1:30:45. Then he rested."]);
}

#[test]
fn ranges_of_times_and_halves_of_the_day() {
    check(
        "en",
        &[
            ("Open 9am-5pm.", "Open nine AM to five PM."),
            ("$5-10", "five to ten dollars"),
            (
                "Open 9 a.m.-5 p.m. daily.",
                "Open nine a.m. to five p.m. daily.",
            ),
            ("10:30 a.m.–1 p.m.", "ten thirty a.m. to one p.m."),
            ("from noon-2 p.m.", "from noon to two p.m."),
            ("midnight-6am", "midnight to six AM"),
            ("9:30am-noon", "nine thirty AM to noon"),
            ("at 10:30-11:30pm", "at ten thirty to eleven thirty PM"),
            ("from 11:00-noon", "from eleven o'clock to noon"),
            ("9:00-5:00 pm", "nine o'clock to five PM"),
            ("At 10:30pm.", "At ten thirty PM."),
            ("At 9am.", "At nine AM."),
            ("at 9:00am", "at nine AM"),
            ("At 10:30PM.", "At ten thirty PM."),
            ("At 2 PM.", "At two PM."),
            ("Phil 6:30pm", "Phil six thirty PM"),
        ],
    );
    unchanged(
        "en",
        &[
            "13pm",
            "0am",
            "9am-5",
            "at 9-5pm",
            "noon-3",
            "afternoon-2pm",
        ],
    );
    keeps_sentences(
        "en",
        &["We open at 9 a.m. Then we rest.", "Open 9am-5 p.m. Come."],
    );
}

#[test]
fn months_with_years_quarters_and_decades() {
    // Not a quarter, or no year after it: the year alone is read.
    check(
        "en",
        &[
            ("Q5 2024", "Q5 twenty twenty-four"),
            ("9 amazing", "nine amazing"),
        ],
    );
    check(
        "en",
        &[
            (
                "In 12/2024 we met.",
                "In December twenty twenty-four we met.",
            ),
            ("01/2024", "January twenty twenty-four"),
            ("12/1999", "December nineteen ninety-nine"),
            (
                "On 2024/12/25 we met.",
                "On December twenty-fifth, twenty twenty-four we met.",
            ),
            (
                "In Q3 2024 sales rose.",
                "In the third quarter of twenty twenty-four sales rose.",
            ),
            ("Q1 1999.", "First quarter of nineteen ninety-nine."),
            ("in the 1960s", "in the nineteen sixties"),
            ("the 1960's", "the nineteen sixties"),
            ("the 1900s", "the nineteen hundreds"),
            ("the 2000s", "the two thousands"),
            ("the 2010s", "the twenty tens"),
            ("the 90s", "the nineties"),
            ("in her 30s", "in her thirties"),
            ("the late 60s", "the late sixties"),
            ("in the '60s", "in the sixties"),
            ("in the ’80s", "in the eighties"),
            ("1960s-era", "nineteen sixties era"),
            (
                "From 1965-66 he worked.",
                "From nineteen sixty-five to sixty-six he worked.",
            ),
            (
                "the 2024–25 season",
                "the twenty twenty-four to twenty-five season",
            ),
            ("1999-00", "nineteen ninety-nine to two thousand"),
            ("1965-1966", "nineteen sixty-five to nineteen sixty-six"),
        ],
    );
    unchanged(
        "en",
        &[
            "1/2024",
            "13/2024",
            "12/3000",
            "12/2024/1",
            "On 12/25 we met.",
            "In 2024/13/01.",
            "Q3",
            "1000s of people",
            "It took 45s.",
            "wait 30s",
            "30s",
            "'99",
            "the 00s",
            "2024-12",
            "2010-11",
            "2008-09",
            "1965-64",
            "1965-660",
            "0965-66",
        ],
    );
    keeps_sentences("en", &["It was 12/2024. Then Q3 2024. The 90s. Fine."]);
}

#[test]
fn quarters_names_clock_times_ratios_and_decades_in_context() {
    check(
        "en",
        &[
            (
                "Q3 2024 results.",
                "Third quarter of twenty twenty-four results.",
            ),
            (
                "In the Q3 2024 report.",
                "In the third quarter of twenty twenty-four report.",
            ),
            ("this Q3 2024", "this third quarter of twenty twenty-four"),
            (
                "The Audi Q3 2024 model.",
                "The Audi Q3 twenty twenty-four model.",
            ),
            ("a Q3 2024 model", "a Q3 twenty twenty-four model"),
            (
                "Logged 2024-12-25 13:30:45 UTC.",
                "Logged December twenty-fifth, twenty twenty-four thirteen thirty and forty-five seconds UTC.",
            ),
            (
                "The train leaves 13:30:45.",
                "The train leaves thirteen thirty and forty-five seconds.",
            ),
            (
                "The 13:30:45 train.",
                "The thirteen thirty and forty-five seconds train.",
            ),
            (
                "It lasted 25:10:00.",
                "It lasted twenty-five hours ten minutes.",
            ),
            (
                "lap time 1:30:45",
                "lap time one hour thirty minutes forty-five seconds",
            ),
            ("At 2 pm.", "At two PM."),
            ("9 a.m.-noon", "nine a.m. to noon"),
            ("John 6:30 pm", "John six, thirty pm"),
            ("the mid-1960s", "the mid nineteen sixties"),
            ("late-90s", "late nineties"),
            ("mid-60s", "mid sixties"),
            ("In the 50s and 60s", "In the fifties and sixties"),
            ("the 60s and 70s", "the sixties and seventies"),
            (
                "the 1950s and 1960s",
                "the nineteen fifties and nineteen sixties",
            ),
            ("1960s-70s", "nineteen sixties to seventies"),
            ("wait 20 and 30s", "wait twenty and 30s"),
            ("12/2024 people", "December twenty twenty-four people"),
        ],
    );
    unchanged(
        "en",
        &[
            "Use 10:10:10 fertilizer.",
            "NPK 20:20:20.",
            "at 25:00:00",
            "mid-45s",
            "pre-60s",
            "mid-2024",
        ],
    );
}

#[test]
fn clock_times_before_a_preposition_and_quarters_after_names() {
    check(
        "en",
        &[
            (
                "At 13:30:45 in London the alarm rang.",
                "At thirteen thirty and forty-five seconds in London the alarm rang.",
            ),
            (
                "At 10:15:00 for the team meeting.",
                "At ten fifteen for the team meeting.",
            ),
            (
                "The meeting at 09:00:00 after breakfast.",
                "The meeting at nine o'clock after breakfast.",
            ),
            (
                "Kickoff 20:45:00 in Paris.",
                "Kickoff twenty forty-five in Paris.",
            ),
            (
                "Logged 2024-12-25 13:30:45 in the log.",
                "Logged December twenty-fifth, twenty twenty-four thirteen thirty and forty-five seconds in the log.",
            ),
            (
                "He finished in 2:05:30.",
                "He finished in two hours five minutes thirty seconds.",
            ),
            (
                "Apple's Q3 2024 results",
                "Apple's third quarter of twenty twenty-four results",
            ),
            (
                "Tesla's Q3 2024.",
                "Tesla's third quarter of twenty twenty-four.",
            ),
            (
                "Tesla Q3 2024 deliveries rose.",
                "Tesla Q3 twenty twenty-four deliveries rose.",
            ),
            ("Audi Q3 2024 models.", "Audi Q3 twenty twenty-four models."),
            (
                "Sales rose. Q3 2024 was strong.",
                "Sales rose. Third quarter of twenty twenty-four was strong.",
            ),
            (
                "during Q3 2024",
                "during the third quarter of twenty twenty-four",
            ),
            (
                "The Q3 2024 report.",
                "The third quarter of twenty twenty-four report.",
            ),
        ],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "en",
        &[
            ("the call 2010-2011", "the call twenty ten to twenty eleven"),
            (
                "call 1234 5678",
                "call one two three four, five six seven eight",
            ),
            ("ZIP 47130", "ZIP four seven one three zero"),
            (
                "zip code 47130-1234",
                "zip code four seven one three zero, one two three four",
            ),
            ("Postcode: 47130", "Postcode: four seven one three zero"),
            (
                "Jeffersonville, IN 47130",
                "Jeffersonville, IN four seven one three zero",
            ),
            (
                "Bangor, ME 04401-1234",
                "Bangor, ME zero four four zero one, one two three four",
            ),
            ("ID 12345", "ID one two three four five"),
            ("ID 00123", "ID zero zero one two three"),
            (
                "No. 12345",
                "number twelve thousand three hundred forty-five",
            ),
            ("No. 012345", "number zero one two three four five"),
            ("order No. 12345", "order number one two three four five"),
            (
                "invoice number 12345",
                "invoice number one two three four five",
            ),
            ("#12345", "number one two three four five"),
            ("[2,500 miles]", "[two thousand five hundred miles]"),
            (
                "Order No. 12345678",
                "Order number one two three four five six seven eight",
            ),
            (
                "order #12345678",
                "order number one two three four five six seven eight",
            ),
            (
                "account 12345678",
                "account one two three four five six seven eight",
            ),
            (
                "Ref: 2024-00123",
                "Ref: two zero two four, zero zero one two three",
            ),
            (
                "ISBN 0-306-40615-2",
                "ISBN zero, three zero six, four zero six one five, two",
            ),
            (
                "ISBN 978-3-16-148410-0",
                "ISBN nine seven eight, three, one six, one four eight four one zero, zero",
            ),
            (
                "ISBN 0-8044-2957-X",
                "ISBN zero, eight zero four four, two nine five seven, X",
            ),
            (
                "978-3-16-148410-0",
                "nine seven eight, three, one six, one four eight four one zero, zero",
            ),
            (
                "4111 1111 1111 1111",
                "four one one one, one one one one, one one one one, one one one one",
            ),
            (
                "3782 822463 10005",
                "three seven eight two, eight two two four six three, one zero zero zero five",
            ),
            (
                "4111-1111-1111-1111",
                "four one one one, one one one one, one one one one, one one one one",
            ),
            (
                "IBAN FR76 3000 6000 0112 3456 7890 189",
                "IBAN FR seven six, three zero zero zero, six zero zero zero, zero one one two, three four five six, seven eight nine zero, one eight nine",
            ),
            (
                "DE89370400440532013000",
                "DE eight nine, three seven zero four, zero zero four four, zero five three two, zero one three zero, zero zero",
            ),
            (
                "GB29 NWBK 6016 1331 9268 19",
                "GB two nine, NWBK, six zero one six, one three three one, nine two six eight, one nine",
            ),
            ("Flight UA123 to Paris", "Flight UA one two three to Paris"),
            ("flight BA 2490", "flight BA two four nine zero"),
            ("Room 4B", "Room four B"),
            ("Gate B12", "Gate B twelve"),
            ("seat 12A", "seat twelve A"),
            ("Platform 9B", "Platform nine B"),
            ("Call 555-1234.", "Call five five five, one two three four."),
            (
                "Call 1-800-555-0199.",
                "Call one, eight zero zero, five five five, zero one nine nine.",
            ),
            (
                "Call (812) 282-1234.",
                "Call eight one two, two eight two, one two three four.",
            ),
            (
                "Call 812-282-1234 ext. 12.",
                "Call eight one two, two eight two, one two three four, extension twelve.",
            ),
            (
                "Call 812-282-1234 x12.",
                "Call eight one two, two eight two, one two three four, extension twelve.",
            ),
            (
                "1-800-555-0199, ext 5",
                "one, eight zero zero, five five five, zero one nine nine, extension five",
            ),
            (
                "Tel. 5551234",
                "Telephone five five five one two three four",
            ),
            (
                "Phone: 282 1234",
                "Phone: two eight two, one two three four",
            ),
            (
                "Fax 812.282.1234",
                "Fax eight one two, two eight two, one two three four",
            ),
            (
                "47130 people",
                "forty-seven thousand one hundred thirty people",
            ),
            (
                "In 2024 47130 people came.",
                "In twenty twenty-four forty-seven thousand one hundred thirty people came.",
            ),
            (
                "Population, 47130 People.",
                "Population, forty-seven thousand one hundred thirty People.",
            ),
            (
                "Room 101 and gate 12",
                "Room one hundred one and gate twelve",
            ),
            ("No. 10 Downing Street", "number ten Downing Street"),
            ("order 66", "order sixty-six"),
            ("ID 1234", "ID twelve thirty-four"),
            (
                "order 12345 kg",
                "order twelve thousand three hundred forty-five kilograms",
            ),
            ("flight 2490", "flight two thousand four hundred ninety"),
            (
                "Chapter 12345",
                "Chapter twelve thousand three hundred forty-five",
            ),
            ("phone 1234", "phone twelve thirty-four"),
            ("(1965)", "(nineteen sixty-five)"),
            ("(2) 3 apples", "(two) three apples"),
            (
                "Call (812) 282-1234 ext. 99.",
                "Call eight one two, two eight two, one two three four, extension ninety-nine.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "MP3, COVID-19, G7 and A4 paper",
            "Room B",
            "Room 4B5",
            "Gate 12345AB",
            "lost 200-1000 pounds",
            "3-1",
            "2010-11",
        ],
    );
    keeps_sentences(
        "en",
        &[
            "Call 555-1234. Then ZIP 47130. Done.",
            "Phone 555-1234. Ext. 12 is mine.",
        ],
    );
}

#[test]
fn numbers_with_a_letter() {
    check(
        "en",
        &[
            ("No. 132A", "number one hundred thirty-two A"),
            (
                "Spiritual Building Stone No. 132A.",
                "Spiritual Building Stone number one hundred thirty-two A.",
            ),
            ("number 132A", "number one hundred thirty-two A"),
            ("#12A", "number twelve A"),
            ("chapter 3A", "chapter three A"),
            ("Apt. 4B", "apartment four B"),
            (
                "Nos. 101A/101B",
                "numbers one hundred one A and one hundred one B",
            ),
            (
                "No. 12A, 12B and 13A",
                "number twelve A, twelve B and thirteen A",
            ),
            ("No. 12A to 13B", "number twelve A to thirteen B"),
            ("No. 12A through 12C", "number twelve A through twelve C"),
            ("No. 12A or 12B", "number twelve A or twelve B"),
            (
                "Nos. 12A, 12B, and 12C",
                "numbers twelve A, twelve B, and twelve C",
            ),
            (
                "Nos. 12A, 12B, or 12C",
                "numbers twelve A, twelve B, or twelve C",
            ),
            ("No. 12A, or 13B", "number twelve A, or thirteen B"),
            ("No. 12A, and the 13B", "number twelve A, and the 13B"),
            ("No.132A", "number one hundred thirty-two A"),
            ("Apt 4B", "apartment four B"),
            ("No. 12A and 3D glasses", "number twelve A and 3D glasses"),
            ("Room 132A", "Room one three two A"),
        ],
    );
    unchanged(
        "en",
        &[
            "132A",
            "the 4K screen",
            "63-0901M",
            "MP3, 3D and A4",
            "4x4",
            "There is no 5G here",
            "no 12V battery, no 10A fuse, no 100W bulbs",
            "say no 2B or not 2B",
            "No 12A",
            "no. 12A",
        ],
    );
    check(
        "en",
        &[
            ("No. 132AB", "number 132AB"),
            ("2nd, 5km", "second, five kilometers"),
            (
                "Revelation 19:13 and 15a",
                "Revelation nineteen, thirteen and 15a",
            ),
        ],
    );
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "en",
        &[
            (
                "Order 12345 shipped.",
                "Order one two three four five shipped.",
            ),
            (
                "Account 12345678 has $5.",
                "Account one two three four five six seven eight has five dollars.",
            ),
            (
                "Policy 12345 covers it.",
                "Policy one two three four five covers it.",
            ),
            (
                "Ticket 123456 is valid.",
                "Ticket one two three four five six is valid.",
            ),
            (
                "Please order 12345 units.",
                "Please order twelve thousand three hundred forty-five units.",
            ),
            ("Dial 555-1234.", "Dial five five five, one two three four."),
            (
                "In (2024) 10 000 people came.",
                "In (twenty twenty-four) ten zero zero zero people came.",
            ),
            (
                "IBAN FR76 3000 6000 0112 3456 7890 189 EUR.",
                "Iban FR seven six, three zero zero zero, six zero zero zero, zero one one two, three four five six, seven eight nine zero, one eight nine EUR.",
            ),
            (
                "Call (812) 282 1234.",
                "Call eight one two, two eight two, one two three four.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "It has 250-1450 calories.",
            "From 800-1066 AD.",
            "Between 450-1750 people came.",
            "Pages 345-1234.",
            "Years 865-1066.",
        ],
    );
}

#[test]
fn email_addresses_links_handles_and_hashtags() {
    check(
        "en",
        &[
            ("user@mail.com", "user at mail dot com"),
            ("Write to user@mail.com.", "Write to user at mail dot com."),
            (
                "first.last_2@mail-box.co.uk, then",
                "first dot last underscore two at mail dash box dot co dot uk, then",
            ),
            ("me+news@example.com", "me plus news at example dot com"),
            (
                "jo123@mail.com",
                "jo one hundred twenty-three at mail dot com",
            ),
            (
                "id0612345@mail.com",
                "id zero six one two three four five at mail dot com",
            ),
            ("me@example.com", "me at example dot com"),
            ("(jane@doe.org).", "(jane at doe dot org)."),
            (
                "Write to JOHN@EXAMPLE.COM now.",
                "Write to john at example dot com now.",
            ),
            ("https://example.com/a?b=1", "example dot com slash a"),
            (
                "See https://example.com/a?b=1 now.",
                "See example dot com slash a now.",
            ),
            ("http://example.org/a#top.", "example dot org slash a."),
            (
                "https://example.com/2024/03/15",
                "example dot com slash two thousand twenty-four slash zero three slash fifteen",
            ),
            ("www.example.org", "w w w dot example dot org"),
            (
                "www.example.com/page2",
                "w w w dot example dot com slash page two",
            ),
            (
                "Visit www.EXAMPLE.com today.",
                "Visit w w w dot EXAMPLE dot com today.",
            ),
            ("WWW.EXAMPLE.COM", "w w w dot example dot com"),
            ("example.com", "example dot com"),
            (
                "Go to example.fr/contact.",
                "Go to example dot fr slash contact.",
            ),
            ("example.com/", "example dot com"),
            (
                "example.com/index.html",
                "example dot com slash index dot html",
            ),
            (
                "Have you seen example.com?",
                "Have you seen example dot com?",
            ),
            ("example.com, then", "example dot com, then"),
            ("on github.io/x", "on github.io/x"),
            ("https://my-site.io", "my dash site dot io"),
            ("@handle", "at handle"),
            ("Follow @jane_doe.", "Follow at jane underscore doe."),
            ("@ElonMusk", "at Elon Musk"),
            ("#hashtag", "hashtag hashtag"),
            ("#BlackLivesMatter", "hashtag Black Lives Matter"),
            ("#Paris2024!", "hashtag Paris two thousand twenty-four!"),
            ("#1", "number one"),
            ("meet @ 5", "meet @ five"),
        ],
    );
    unchanged(
        "en",
        &[
            "C#",
            "F# and C# code",
            "# Title",
            "## Title",
            "#",
            "@",
            "@5",
            "@john.doe",
            "@handle's",
            "#mot_clé",
            "user@@mail.com",
            "user@mail",
            "user@mail.c0m",
            "a@b.c",
            "did it.it was",
            "end.de was",
            "the U.S.A. and the U.K.",
            "a.m.",
            "St.John",
            "example.com//a",
            "example.com/%20",
            "localhost:8000",
            "*bold* and _italic_",
            "[link](text)",
            "😀@😀",
        ],
    );
    keeps_sentences(
        "en",
        &[
            "Write to user@mail.com. Then call.",
            "See example.com/a. Then go.",
            "Is it example.com? Yes.",
            "Visit https://example.com/a?b=1. Done.",
            "Follow @jane. Tag #Paris. Bye.",
        ],
    );
}

#[test]
fn versions_and_file_names() {
    check(
        "en",
        &[
            ("v2.3.1", "version two point three point one"),
            ("version 2.3.1", "version two point three point one"),
            ("Version 2.0.1", "Version two point zero point one"),
            ("v1.9", "version one point nine"),
            ("Version 1.2.3", "Version one point two point three"),
            ("in v2.10.", "in version two point ten."),
            ("v1.05", "version one point zero five"),
            ("file.txt", "file dot TXT"),
            ("Open report.pdf.", "Open report dot PDF."),
            (
                "my-notes_v2.docx",
                "my dash notes underscore v two dot DOCX",
            ),
            ("song.mp3", "song dot MP three"),
            ("Node.js", "Node dot JS"),
            ("PHOTO.JPG", "Photo dot JPG"),
        ],
    );
    unchanged(
        "en",
        &[
            "v2",
            "V2.3",
            "v2.3.1-beta",
            "v2.",
            "version two",
            "file.Txt",
            "file.xyz",
            ".pdf",
            "archive.tar.gz",
            "Python3",
        ],
    );
    check("en", &[("Python 3.12", "Python three point one two")]);
}

#[test]
fn street_addresses() {
    check(
        "en",
        &[
            (
                "123 Main St., Apt. 4, Springfield, IL 62704",
                "one hundred twenty-three Main Street, apartment four, Springfield, IL six two seven zero four",
            ),
            ("5th Ave.", "fifth Avenue."),
            ("on 5th Ave. near", "on fifth Avenue near"),
            ("We live on Oak Dr.", "We live on Oak Drive."),
            ("We live on Oak Dr., near", "We live on Oak Drive, near"),
            ("on Elm St", "on Elm Street"),
            ("on Sunset Blvd. Then we", "on Sunset Boulevard. Then we"),
            ("12 Mill Rd", "twelve Mill Road"),
            ("on Park Ln. today", "on Park Lane today"),
            ("on Elm Ct.", "on Elm Court."),
            ("Apt 4", "apartment four"),
            ("Ste. 200", "suite two hundred"),
            ("St. John", "Saint John"),
            ("Mount St. Helens", "Mount Saint Helens"),
            ("met Dr. Smith", "met Doctor Smith"),
            ("on Oak Dr. Smith lives", "on Oak Doctor Smith lives"),
            ("Ask Dr. Who", "Ask Doctor Who"),
        ],
    );
    unchanged(
        "en",
        &[
            "Elm St. was",
            "Hi Dr.",
            "Hartford, Ct.",
            "the Dr. said",
            "we st. here",
            "Main Stx",
            "Apt. B",
            "and Gounod Ave Maria",
            "IL",
        ],
    );
}

#[test]
fn links_and_streets_in_context() {
    check(
        "en",
        &[
            (
                "I live on Oak Ave.  Then I moved.",
                "I live on Oak Avenue.  Then I moved.",
            ),
            (
                "I live on Oak Ave.\n\nThen I moved.",
                "I live on Oak Avenue.\n\nThen I moved.",
            ),
            (
                "\"I live on Main St.\" She smiled.",
                "\"I live on Main Street.\" She smiled.",
            ),
            (
                "I live on Main St.) Then left.",
                "I live on Main Street.) Then left.",
            ),
            ("We had the 3 Dr. visits.", "We had the three Dr. visits."),
            (
                "Tests: 3 Dr. visits, 2 Ave. stops.",
                "Tests: three Dr. visits, two Ave. stops.",
            ),
            ("We drove 5 Rd. miles", "We drove five Rd. miles"),
            ("The 1 St. is wide", "The one St. is wide"),
            (
                "on 5th Ave. near 12 Elm St.",
                "on fifth Avenue near twelve Elm Street.",
            ),
            ("HTTPS://EXAMPLE.COM", "example dot com"),
            (
                "See HTTPS://EXAMPLE.ORG/PAGE today.",
                "See example dot org slash page today.",
            ),
            ("Visit EXAMPLE.COM today.", "Visit example dot com today."),
            ("VISIT EXAMPLE.COM TODAY.", "Visit example dot com today."),
            ("[t](https://x.com)", "[t](x dot com)"),
            ("Mail <a@b.com>.", "Mail <a at b dot com>."),
            ("x.com", "x dot com"),
            ("X.com", "X dot com"),
            ("go to example.za", "go to example dot za"),
            ("'user@mail.com'", "'user at mail dot com'"),
            ("Example.com", "Example dot com"),
            (
                "call 555-1234 or mail a@b.com",
                "call five five five, one two three four or mail a at b dot com",
            ),
            ("ID 12345@x.com", "ID one two three four five at x dot com"),
            (
                "Call 1-800-555-0199 ext. 12 or visit help.com/support.",
                "Call one, eight zero zero, five five five, zero one nine nine, extension twelve or visit help dot com slash support.",
            ),
            (
                "Jeffersonville, IN 47130 on 5th Ave.",
                "Jeffersonville, IN four seven one three zero on fifth Avenue.",
            ),
        ],
    );
    unchanged(
        "en",
        &[
            "in Hartford Ct and",
            "#fff",
            "#FF5733",
            "#include <stdio.h>",
            "#define X",
            "#endif",
            "10.30.com",
            "e.g.example.com",
            "@user's",
            "ASP.NET",
            "He said hello.Com is a word.",
            "It ended.Info follows.",
            "Don't.com",
            "example.com:8080/a",
        ],
    );
    keeps_sentences(
        "en",
        &[
            "I live on Oak Ave.  Then I moved.",
            "I live on Oak Ave.\n\nThen I moved.",
            "\"I live on Main St.\" She smiled.",
            "I live on Main St.) Then left.",
        ],
    );
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "en",
        &[
            ("Mar. 10:30", "Mar. ten thirty"),
            ("Num. 6:24", "Numbers six, twenty-four"),
            ("Rom. 8:28", "Romans eight, twenty-eight"),
            ("Rev. 3:20", "Revelation three, twenty"),
            ("Gen. 1:1", "Genesis one, one"),
            ("Mt 5:3", "Matthew five, three"),
            ("Jn 3:16", "John three, sixteen"),
            ("Act 2:38", "Acts two, thirty-eight"),
            ("Col. 1:15", "Colossians one, fifteen"),
            ("Ex. 3:14", "Exodus three, fourteen"),
            ("Num. 6:24", "Numbers six, twenty-four"),
            ("1 Cor. 13:4", "first Corinthians thirteen, four"),
            ("1 Kgs 3:5", "first Kings three, five"),
            ("John 3.16", "John three point one six"),
            ("Phil 4:13", "Phil four, thirteen"),
            ("Ephesians 5:18;6:10", "Ephesians five, eighteen; six, ten"),
        ],
    );
    unchanged(
        "en",
        &["Rev. Smith", "Mt. Everest", "Col. Sanders", "Ex. wife"],
    );
    check(
        "en",
        &[
            ("Act 3", "Act three"),
            ("Col. 3", "Col. three"),
            ("Phil 6:30 pm", "Phil six thirty PM"),
        ],
    );
    keeps_sentences("en", &["Read Jn 3:16. Then pray."]);
}

#[test]
fn phone_numbers_after_a_country_code() {
    check(
        "en",
        &[(
            "+1 555 123 4567",
            "plus one, five five five, one two three, four five six seven",
        )],
    );
}

#[test]
fn o_clock_after_a_clock_time_is_said_once() {
    check(
        "en",
        &[
            ("At 3:00 o'clock", "At three o'clock"),
            ("at 3 o'clock", "at three o'clock"),
            ("3:30 o'clock.", "three thirty o'clock."),
        ],
    );
    unchanged("en", &["+1,000 visitors", "+5 points"]);
}

#[test]
fn roman_numbered_books_and_comma_references() {
    check(
        "en",
        &[
            ("I Sam. 15:22", "first Samuel fifteen, twenty-two"),
            ("II Cor.5:10", "second Corinthians five, ten"),
            ("II Kings 2:12", "second Kings two, twelve"),
            ("Jn,3:16", "John three, sixteen"),
        ],
    );
    unchanged("en", &["I John went"]);
}

#[test]
fn weekdays_and_months_before_times_are_no_books() {
    check(
        "en",
        &[
            (
                "On 2 Mar. 10:30 we meet.",
                "On two Mar. ten thirty we meet.",
            ),
            ("3 Mar. 4:5", "three Mar. four, five"),
            ("I Mar. 10:30", "I Mar. ten thirty"),
            ("On 1 Sam. 15:22", "On first Samuel fifteen, twenty-two"),
            (
                "Read 1 Sam. 15:22.",
                "Read first Samuel fifteen, twenty-two.",
            ),
        ],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "en",
        &[
            ("(I Peter 5: 7)", "(first Peter five, seven)"),
            (
                "(1 Thessalonians 1: 4-6)",
                "(first Thessalonians one, four to six)",
            ),
            ("(I John 1 :9)", "(first John one, nine)"),
            ("(II Tim. 3)", "(second Timothy three)"),
            (
                "(I Cor. 10: 1-4; Gen. 3:15)",
                "(first Corinthians ten, one to four; Genesis three, fifteen)",
            ),
            ("I John 3", "I John three"),
            ("at 6: 10", "at six: ten"),
            ("John has 2: 3 kids", "John has two: three kids"),
            ("John 3: 16 people", "John three: sixteen people"),
            ("(John 5. 18)", "(John five. eighteen)"),
            (
                "Chapter 5. 18 people came.",
                "Chapter five. eighteen people came.",
            ),
        ],
    );
    keeps_sentences("en", &["Chapter 5. 18 people came."]);
}

#[test]
fn spaced_references_before_no_time() {
    check(
        "en",
        &[
            ("Meet Mark 10: 00!", "Meet Mark ten: zero zero!"),
            ("Mar 5: 30", "March fifth: thirty"),
            ("Sam 5: 30", "Sam five: thirty"),
            (
                "(II Chron 26: 16-21)",
                "(second Chronicles twenty-six, sixteen to twenty-one)",
            ),
            ("Read John 5: 18.", "Read John five, eighteen."),
        ],
    );
    keeps_sentences("en", &["Meet Mark 10: 00!", "Read John 5: 18."]);
}

#[test]
fn numbered_book_abbreviations_are_books_only_after_their_number() {
    check(
        "en",
        &[
            ("Chron 10:30", "Chron ten thirty"),
            (
                "(II Chron 26: 16-21)",
                "(second Chronicles twenty-six, sixteen to twenty-one)",
            ),
        ],
    );
}

#[test]
fn references_glued_and_after_a_hyphen_and_a_space() {
    check(
        "en",
        &[
            ("John 10:05", "John ten, five"),
            ("Romans3:16", "Romans three, sixteen"),
            (
                "(Romans 8:28- 30)",
                "(Romans eight, twenty-eight to thirty)",
            ),
            ("Dan 10.7", "Dan ten point seven"),
        ],
    );
}

#[test]
fn a_verse_may_start_with_a_zero_after_a_book_name() {
    check(
        "en",
        &[("Psalm 119:05", "Psalm one hundred nineteen, five")],
    );
}

#[test]
fn a_book_with_its_period_keeps_a_zero_led_verse() {
    check(
        "en",
        &[
            ("Rom. 8:01", "Romans eight, one"),
            ("Gen 1:01", "Genesis one, one"),
        ],
    );
}
