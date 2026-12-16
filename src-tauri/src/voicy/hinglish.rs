//! Devanagari → Roman Hinglish, the way people actually type Hindi in chat.
//!
//! Speech models write Hindi in Devanagari. Most people type Hindi in Latin
//! letters ("kal meeting hai"), so Voicy converts by default. This is not a
//! scholarly transliteration (no diacritics, no ISO 15919): it targets the
//! casual spellings people use, e.g. "nahi", "accha", "kya", "karna".
//!
//! Two layers:
//! 1. A dictionary of high-frequency words with their conventional spelling.
//! 2. Rules for everything else: letter mapping, Hindi schwa deletion
//!    (करना → "karna", not "karana"), long vowels doubled mid-word
//!    ("baat", "theek") but single at the end ("karta", "paani").
//!
//! Only Devanagari runs are touched; English words, digits and punctuation
//! pass through unchanged, so code-mixed text stays intact.

use std::collections::HashMap;
use std::sync::OnceLock;

/// True for characters in the Devanagari block.
fn is_devanagari(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

/// Whether `text` has any Devanagari letter worth converting.
pub fn contains_devanagari(text: &str) -> bool {
    text.chars().any(is_devanagari)
}

/// Converts every Devanagari word in `text` to Roman Hinglish.
pub fn to_hinglish(text: &str) -> String {
    if !contains_devanagari(text) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    for c in text.chars() {
        if is_word_char(c) {
            word.push(c);
            continue;
        }
        flush_word(&mut word, &mut out);
        out.push_str(&map_punctuation(c));
    }
    flush_word(&mut word, &mut out);
    capitalize_sentences(&out, text)
}

/// Devanagari letters and signs that belong inside a word (not danda/digits).
fn is_word_char(c: char) -> bool {
    is_devanagari(c)
        && !matches!(c, '\u{0964}' | '\u{0965}')
        && !('\u{0966}'..='\u{096F}').contains(&c)
}

fn flush_word(word: &mut String, out: &mut String) {
    if word.is_empty() {
        return;
    }
    out.push_str(&romanize_word(word));
    word.clear();
}

fn map_punctuation(c: char) -> String {
    match c {
        '\u{0964}' | '\u{0965}' => ".".to_string(),
        '\u{0966}'..='\u{096F}' => char::from(b'0' + (c as u32 - 0x0966) as u8).to_string(),
        other => other.to_string(),
    }
}

/// Devanagari has no letter case, so converted text needs sentence casing:
/// the first letter after a sentence end is capitalized, and the very first
/// letter too when the text opens with a Devanagari word.
fn capitalize_sentences(converted: &str, original: &str) -> String {
    let starts_with_devanagari = original
        .trim_start()
        .chars()
        .next()
        .is_some_and(is_word_char);
    let mut out = String::with_capacity(converted.len());
    let mut at_sentence_start = starts_with_devanagari;
    let mut after_terminator = false;
    for c in converted.chars() {
        if at_sentence_start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            at_sentence_start = false;
            continue;
        }
        if c.is_alphabetic() {
            after_terminator = false;
        }
        if matches!(c, '.' | '?' | '!') {
            after_terminator = true;
        } else if after_terminator && c.is_whitespace() {
            at_sentence_start = true;
            after_terminator = false;
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------------------
// Dictionary
// ---------------------------------------------------------------------------

/// Conventional chat spellings for the most frequent Hindi words, where the
/// rules alone would produce something readable but unusual.
const COMMON_WORDS: &[(&str, &str)] = &[
    ("है", "hai"),
    ("हैं", "hain"),
    ("हूँ", "hoon"),
    ("हूं", "hoon"),
    ("हो", "ho"),
    ("था", "tha"),
    ("थी", "thi"),
    ("थे", "the"),
    ("में", "mein"),
    ("मैं", "main"),
    ("नहीं", "nahi"),
    ("नही", "nahi"),
    ("ना", "na"),
    ("न", "na"),
    ("क्या", "kya"),
    ("क्यों", "kyun"),
    ("क्यूँ", "kyun"),
    ("कैसे", "kaise"),
    ("कैसा", "kaisa"),
    ("कैसी", "kaisi"),
    ("कहाँ", "kahan"),
    ("कहां", "kahan"),
    ("कब", "kab"),
    ("कौन", "kaun"),
    ("कितना", "kitna"),
    ("के", "ke"),
    ("की", "ki"),
    ("का", "ka"),
    ("को", "ko"),
    ("से", "se"),
    ("पर", "par"),
    ("और", "aur"),
    ("या", "ya"),
    ("भी", "bhi"),
    ("तो", "toh"),
    ("ही", "hi"),
    ("हम", "hum"),
    ("तुम", "tum"),
    ("आप", "aap"),
    ("यह", "yeh"),
    ("ये", "ye"),
    ("वह", "woh"),
    ("वो", "wo"),
    ("वे", "ve"),
    ("इस", "is"),
    ("उस", "us"),
    ("इसे", "ise"),
    ("उसे", "use"),
    ("मुझे", "mujhe"),
    ("तुझे", "tujhe"),
    ("हमें", "humein"),
    ("तुम्हें", "tumhe"),
    ("आपको", "aapko"),
    ("मेरा", "mera"),
    ("मेरी", "meri"),
    ("मेरे", "mere"),
    ("तेरा", "tera"),
    ("तेरी", "teri"),
    ("हमारा", "hamara"),
    ("हमारी", "hamari"),
    ("तुम्हारा", "tumhara"),
    ("तुम्हारी", "tumhari"),
    ("आपका", "aapka"),
    ("आपकी", "aapki"),
    ("उसका", "uska"),
    ("उसकी", "uski"),
    ("इसका", "iska"),
    ("इसकी", "iski"),
    ("कुछ", "kuch"),
    ("सब", "sab"),
    ("बहुत", "bahut"),
    ("अच्छा", "accha"),
    ("अच्छी", "acchi"),
    ("अच्छे", "acche"),
    ("ठीक", "theek"),
    ("हाँ", "haan"),
    ("हां", "haan"),
    ("जी", "ji"),
    ("अभी", "abhi"),
    ("कभी", "kabhi"),
    ("सभी", "sabhi"),
    ("कल", "kal"),
    ("आज", "aaj"),
    ("लेकिन", "lekin"),
    ("मगर", "magar"),
    ("चाहिए", "chahiye"),
    ("सकता", "sakta"),
    ("सकती", "sakti"),
    ("सकते", "sakte"),
    ("वाला", "wala"),
    ("वाली", "wali"),
    ("वाले", "wale"),
    ("दिया", "diya"),
    ("लिया", "liya"),
    ("किया", "kiya"),
    ("गया", "gaya"),
    ("गई", "gayi"),
    ("गए", "gaye"),
    ("बात", "baat"),
    ("यार", "yaar"),
    ("भाई", "bhai"),
    ("एक", "ek"),
    ("दो", "do"),
    ("तीन", "teen"),
    ("चार", "chaar"),
    ("पाँच", "paanch"),
    ("पांच", "paanch"),
    ("फिर", "phir"),
    ("अगर", "agar"),
    ("जब", "jab"),
    ("तब", "tab"),
    ("जैसे", "jaise"),
    ("वैसे", "vaise"),
    ("ऐसा", "aisa"),
    ("ऐसे", "aise"),
    ("मतलब", "matlab"),
    ("शायद", "shayad"),
    ("ज़रूर", "zaroor"),
    ("जरूर", "zaroor"),
    ("प्लीज़", "please"),
    ("प्लीज", "please"),
    ("थैंक्यू", "thank you"),
    ("ओके", "okay"),
    ("मैसेज", "message"),
    ("मीटिंग", "meeting"),
    ("फ़ोन", "phone"),
    ("फोन", "phone"),
    ("मिनट", "minute"),
];

fn dictionary() -> &'static HashMap<&'static str, &'static str> {
    static DICT: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    DICT.get_or_init(|| COMMON_WORDS.iter().copied().collect())
}

// ---------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------

const VIRAMA: char = '\u{094D}';
const NUKTA: char = '\u{093C}';
const ANUSVARA: char = '\u{0902}';
const CHANDRABINDU: char = '\u{0901}';
const VISARGA: char = '\u{0903}';

#[derive(Clone, Debug, PartialEq)]
enum Vowel {
    /// The unwritten "a" every consonant carries.
    Inherent,
    /// Silenced by a virama (half letter) or by schwa deletion.
    Silent,
    /// A written vowel sign or independent vowel.
    Written(VowelSound),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum VowelSound {
    A,
    Aa,
    I,
    Ii,
    U,
    Uu,
    E,
    Ai,
    O,
    Au,
    Ri,
}

#[derive(Clone, Debug)]
struct Syllable {
    consonant: Option<String>,
    vowel: Vowel,
    nasal: bool,
    visarga: bool,
}

fn consonant(c: char, nukta: bool) -> Option<&'static str> {
    if nukta {
        return Some(match c {
            'क' => "q",
            'ख' => "kh",
            'ग' => "g",
            'ज' => "z",
            'फ' => "f",
            'ड' => "d",
            'ढ' => "dh",
            _ => return consonant(c, false),
        });
    }
    Some(match c {
        'क' => "k",
        'ख' => "kh",
        'ग' => "g",
        'घ' => "gh",
        'ङ' => "n",
        'च' => "ch",
        'छ' => "chh",
        'ज' => "j",
        'झ' => "jh",
        'ञ' => "n",
        'ट' => "t",
        'ठ' => "th",
        'ड' => "d",
        'ढ' => "dh",
        'ण' => "n",
        'त' => "t",
        'थ' => "th",
        'द' => "d",
        'ध' => "dh",
        'न' => "n",
        'प' => "p",
        'फ' => "ph",
        'ब' => "b",
        'भ' => "bh",
        'म' => "m",
        'य' => "y",
        'र' => "r",
        'ल' => "l",
        'व' => "v",
        'श' => "sh",
        'ष' => "sh",
        'स' => "s",
        'ह' => "h",
        // Precomposed nukta letters (U+0958..U+095F).
        '\u{0958}' => "q",
        '\u{0959}' => "kh",
        '\u{095A}' => "g",
        '\u{095B}' => "z",
        '\u{095C}' => "d",
        '\u{095D}' => "dh",
        '\u{095E}' => "f",
        '\u{095F}' => "y",
        _ => return None,
    })
}

fn vowel_sign(c: char) -> Option<VowelSound> {
    Some(match c {
        'ा' => VowelSound::Aa,
        'ि' => VowelSound::I,
        'ी' => VowelSound::Ii,
        'ु' => VowelSound::U,
        'ू' => VowelSound::Uu,
        'ृ' => VowelSound::Ri,
        'े' => VowelSound::E,
        'ै' => VowelSound::Ai,
        'ो' => VowelSound::O,
        'ौ' => VowelSound::Au,
        'ॉ' => VowelSound::O,
        'ॅ' => VowelSound::E,
        _ => return None,
    })
}

fn independent_vowel(c: char) -> Option<VowelSound> {
    Some(match c {
        'अ' => VowelSound::A,
        'आ' => VowelSound::Aa,
        'इ' => VowelSound::I,
        'ई' => VowelSound::Ii,
        'उ' => VowelSound::U,
        'ऊ' => VowelSound::Uu,
        'ऋ' => VowelSound::Ri,
        'ए' => VowelSound::E,
        'ऐ' => VowelSound::Ai,
        'ओ' => VowelSound::O,
        'औ' => VowelSound::Au,
        'ऑ' => VowelSound::O,
        'ऍ' => VowelSound::E,
        _ => return None,
    })
}

/// Splits a Devanagari word into syllables (consonant + vowel), keeping
/// unknown characters as their own literal syllable.
fn parse(word: &str) -> Vec<Syllable> {
    let chars: Vec<char> = word.chars().collect();
    let mut out: Vec<Syllable> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let has_nukta = chars.get(i + 1) == Some(&NUKTA);
        if let Some(cons) = consonant(c, has_nukta) {
            out.push(Syllable {
                consonant: Some(cons.to_string()),
                vowel: Vowel::Inherent,
                nasal: false,
                visarga: false,
            });
            i += if has_nukta { 2 } else { 1 };
            continue;
        }
        if let Some(v) = independent_vowel(c) {
            out.push(Syllable {
                consonant: None,
                vowel: Vowel::Written(v),
                nasal: false,
                visarga: false,
            });
        } else if let Some(v) = vowel_sign(c) {
            if let Some(last) = out.last_mut() {
                last.vowel = Vowel::Written(v);
            }
        } else if c == VIRAMA {
            if let Some(last) = out.last_mut() {
                last.vowel = Vowel::Silent;
            }
        } else if c == ANUSVARA || c == CHANDRABINDU {
            if let Some(last) = out.last_mut() {
                last.nasal = true;
            }
        } else if c == VISARGA {
            if let Some(last) = out.last_mut() {
                last.visarga = true;
            }
        } else if c != NUKTA {
            out.push(Syllable {
                consonant: Some(c.to_string()),
                vowel: Vowel::Silent,
                nasal: false,
                visarga: false,
            });
        }
        i += 1;
    }
    out
}

fn has_sounded_vowel(s: &Syllable) -> bool {
    !matches!(s.vowel, Vowel::Silent)
}

/// Hindi schwa deletion. The inherent "a" is silent:
/// - at the end of a word, unless the word is a single letter or ends in a
///   cluster with r/y/v (मित्र → "mitra");
/// - in the middle of a word between a vowel and a consonant+vowel
///   (V C _ C V): करना → "karna", समझना → "samajhna" → "samjhna".
///
/// The medial rule runs left to right and never deletes two in a row.
fn delete_schwas(syllables: &mut [Syllable]) {
    let n = syllables.len();
    if n >= 2 && syllables[n - 1].vowel == Vowel::Inherent && !syllables[n - 1].nasal {
        // A cluster ending in r/y/v keeps its "a" (मित्र → "mitra"); other
        // clusters lose it like any final consonant (फ़िल्म → "film").
        let keeps_a = syllables[n - 2].vowel == Vowel::Silent
            && matches!(syllables[n - 1].consonant.as_deref(), Some("r" | "y" | "v"));
        if !keeps_a {
            syllables[n - 1].vowel = Vowel::Silent;
        }
    }
    let mut previous_deleted = false;
    for i in 1..n.saturating_sub(1) {
        let deletable = syllables[i].vowel == Vowel::Inherent
            && !syllables[i].nasal
            && syllables[i].consonant.is_some()
            && !previous_deleted
            && has_sounded_vowel(&syllables[i - 1])
            // A nasal or visarga already closes the previous syllable; dropping
            // this "a" too would stack three consonants (ज़िंदगी → "zindagi").
            && !syllables[i - 1].nasal
            && !syllables[i - 1].visarga
            && syllables[i + 1].consonant.is_some()
            && has_sounded_vowel(&syllables[i + 1]);
        if deletable {
            syllables[i].vowel = Vowel::Silent;
            previous_deleted = true;
        } else {
            previous_deleted = false;
        }
    }
}

fn is_labial(consonant: Option<&String>) -> bool {
    consonant.is_some_and(|c| matches!(c.as_str(), "p" | "ph" | "b" | "bh" | "m" | "f"))
}

/// Rewrites precomposed nukta letters (U+0958..U+095F) as base letter + nukta,
/// so words match the dictionary whichever form the model emitted.
fn decompose_nukta(word: &str) -> String {
    let mut out = String::with_capacity(word.len() + 4);
    for c in word.chars() {
        let base = match c {
            '\u{0958}' => Some('\u{0915}'),
            '\u{0959}' => Some('\u{0916}'),
            '\u{095A}' => Some('\u{0917}'),
            '\u{095B}' => Some('\u{091C}'),
            '\u{095C}' => Some('\u{0921}'),
            '\u{095D}' => Some('\u{0922}'),
            '\u{095E}' => Some('\u{092B}'),
            '\u{095F}' => Some('\u{092F}'),
            _ => None,
        };
        match base {
            Some(b) => {
                out.push(b);
                out.push(NUKTA);
            }
            None => out.push(c),
        }
    }
    out
}

fn romanize_word(word: &str) -> String {
    let word = decompose_nukta(word);
    let word = word.as_str();
    if let Some(known) = dictionary().get(word) {
        return (*known).to_string();
    }

    let mut syllables = parse(word);
    delete_schwas(&mut syllables);

    let n = syllables.len();
    let mut out = String::new();
    for i in 0..n {
        let s = &syllables[i];
        let is_last = i == n - 1;
        // Last syllable that carries a sound: long vowels there are written short.
        let is_final_sound = is_last
            || syllables[i + 1..]
                .iter()
                .all(|later| later.consonant.is_none() && !has_sounded_vowel(later));

        if let Some(cons) = &s.consonant {
            // Geminate aspirate: च्छ → "cch" (accha), not "chchh".
            let previous_silent_ch = i > 0
                && syllables[i - 1].vowel == Vowel::Silent
                && syllables[i - 1].consonant.as_deref() == Some("ch");
            if (cons == "ch" || cons == "chh") && previous_silent_ch {
                // "...ch" + "ch" → "...cch" (baccha, accha).
                out.pop();
                out.push_str("ch");
            } else if cons == "n"
                && i > 0
                && syllables[i - 1].consonant.as_deref() == Some("j")
                && syllables[i - 1].vowel == Vowel::Silent
            {
                // ज्ञ → "gy" (gyaan).
                out.truncate(out.len() - 1);
                out.push_str("gy");
            } else {
                out.push_str(cons);
            }
        }

        let vowel = match &s.vowel {
            Vowel::Inherent => "a",
            Vowel::Silent => "",
            Vowel::Written(sound) => match sound {
                VowelSound::A => "a",
                VowelSound::Aa => {
                    if is_final_sound {
                        "a"
                    } else {
                        "aa"
                    }
                }
                VowelSound::I => "i",
                VowelSound::Ii => {
                    if is_final_sound {
                        "i"
                    } else {
                        "ee"
                    }
                }
                VowelSound::U => "u",
                VowelSound::Uu => {
                    if is_final_sound {
                        "u"
                    } else {
                        "oo"
                    }
                }
                VowelSound::E => "e",
                VowelSound::Ai => "ai",
                VowelSound::O => "o",
                VowelSound::Au => "au",
                VowelSound::Ri => "ri",
            },
        };
        out.push_str(vowel);

        if s.nasal {
            let next_cons = syllables
                .get(i + 1)
                .and_then(|next| next.consonant.as_ref());
            out.push(if is_labial(next_cons) { 'm' } else { 'n' });
        }
        if s.visarga {
            out.push('h');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_latin_text_alone() {
        assert_eq!(to_hinglish("kal meeting hai, ok?"), "kal meeting hai, ok?");
    }

    #[test]
    fn common_words_use_chat_spellings() {
        assert_eq!(to_hinglish("क्या हाल है"), "Kya haal hai");
        assert_eq!(to_hinglish("मुझे नहीं पता"), "Mujhe nahi pata");
        assert_eq!(to_hinglish("अच्छा ठीक है"), "Accha theek hai");
    }

    #[test]
    fn schwa_deletion() {
        assert_eq!(romanize_word("करना"), "karna");
        assert_eq!(romanize_word("समझ"), "samajh");
        assert_eq!(romanize_word("बचपन"), "bachpan");
        assert_eq!(romanize_word("कमरा"), "kamra");
        assert_eq!(romanize_word("रहना"), "rahna");
        assert_eq!(romanize_word("समय"), "samay");
        assert_eq!(romanize_word("मित्र"), "mitra");
        assert_eq!(romanize_word("घर"), "ghar");
    }

    #[test]
    fn long_vowels_mid_word_and_final() {
        assert_eq!(romanize_word("काम"), "kaam");
        assert_eq!(romanize_word("करता"), "karta");
        assert_eq!(romanize_word("पानी"), "paani");
        assert_eq!(romanize_word("सीख"), "seekh");
    }

    #[test]
    fn nasals_and_clusters() {
        assert_eq!(romanize_word("हिंदी"), "hindi");
        assert_eq!(romanize_word("संबंध"), "sambandh");
        assert_eq!(romanize_word("लोगों"), "logon");
        assert_eq!(romanize_word("ज्ञान"), "gyaan");
        assert_eq!(romanize_word("बच्चा"), "baccha");
    }

    #[test]
    fn nukta_letters() {
        assert_eq!(romanize_word("ज़िंदगी"), "zindagi");
        assert_eq!(romanize_word("फ़िल्म"), "film");
    }

    #[test]
    fn code_mixed_sentence_keeps_english_and_punctuation() {
        assert_eq!(
            to_hinglish("कल 3 बजे meeting है। ठीक है?"),
            "Kal 3 baje meeting hai. Theek hai?"
        );
    }

    #[test]
    fn precomposed_and_decomposed_nukta_match() {
        assert_eq!(romanize_word("\u{095B}\u{0930}\u{0942}\u{0930}"), "zaroor");
        assert_eq!(
            romanize_word("\u{091C}\u{093C}\u{0930}\u{0942}\u{0930}"),
            "zaroor"
        );
    }

    #[test]
    fn devanagari_digits_become_ascii() {
        assert_eq!(to_hinglish("१० मिनट"), "10 minute");
    }
}
