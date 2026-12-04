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
    unchanged(
        "en",
        &["at 25:00", "at 12:60", "at 3:1", "12:30:45", "10:30am"],
    );
}

#[test]
fn chapter_and_verse_after_a_name() {
    check(
        "en",
        &[
            ("John 3:16", "John three, sixteen"),
            ("Psalm 23:1-6", "Psalm twenty-three, one to six"),
            ("1 Corinthians 13:4", "one Corinthians thirteen, four"),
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
    // Not ranges: a score, a phone number part, a code.
    unchanged(
        "en",
        &["3-1", "555-1234", "COVID-19", "5-year-old", "2010-11"],
    );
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
            "1/5", "24/7", "5/3", "a/b/c", "w/o", "AT&T", "R&D", "x = y", "a + b", "i++", "C#",
            "#hashtag", "~", "km/h",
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
            "Version 2.0.1",
            "v1.9",
            "Python3",
            "x86_64",
            "x86",
            "0x1F",
            "H2O",
            "1960s",
            "COVID-19",
            "https://example.com/2024/03/15",
            "www.example.com/page2",
            "me@example.com",
            "jo123@mail.com",
            "/usr/lib/x86_64-linux-gnu",
            "C:\\Users\\me\\file1.txt",
            "f(42)",
            "array[3]",
            "--port=8000",
            "1920x1080",
            "5'11",
            "a1b2",
            "USA",
            "NASA",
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
