//! Day 1: Dear Santa
//!
//! The letters are a mess. Help Pip tidy them up!
//!
//! Each function below has a `todo!()` in it. That's a placeholder that
//! compiles fine but panics ("not yet implemented") when it runs. Replace
//! each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-01
//! ```
use std::collections::VecDeque;
/// Write a tidy record for the new system: `"name: {name}, town: {town}"`.
pub fn make_record(name: &str, town: &str) -> String {
    format!("name: {name}, town: {town}")
}

/// Find the town in a sign-off like `"Love, Ada from Tromsø"`.
///
/// - The town is whatever comes after the *last* `" from "`, with spaces trimmed.
/// - If there's no `" from "` at all, return `"Unknown"`.
pub fn extract_town(sign_off: &str) -> String {
    if !sign_off.contains("from") {
        return "Unknown".to_string();
    } else if sign_off.is_empty() {
        return "Unknown".to_string();
    }
    let town_part = sign_off
        .split_whitespace()
        .next_back()
        .expect("the file had no parts");
    town_part.to_string()
}

/// Capitalise one word: first letter uppercase, the rest lowercase.
///
/// `"zOË"` becomes `"Zoë"`. An empty word stays empty.
pub fn capitalise(word: &str) -> String {
    let lower_word = word.trim().to_lowercase();
    let mut c = lower_word.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().chain(c).collect(),
    }
}

/// Tidy up a child's name.
///
/// - Remove spaces from the start and end.
/// - Squash runs of spaces between words down to one space.
/// - Use `capitalise` on each word.
///
/// `"  zOË   mAY "` becomes `"Zoë May"`.
///
/// Notice the types: we *borrow* the messy text (`&str`) and hand back a
/// brand new, *owned* `String` that we built ourselves.
pub fn clean_name(raw: &str) -> String {
    let clean_nam = raw.trim().to_lowercase();
    let cleaner: Vec<_> = clean_nam.split_whitespace().map(|v| v.trim()).collect();
    //println!("clean nam is {:?}", &cleaner);
    let mut result = Vec::new();
    for c in cleaner {
        result.push(capitalise(c));
    }
    let result_name = result.join(" ");
    result_name.to_string()
}

/// Find the child's name in a sign-off like `"Love, zoë may from Tromsø"`.
///
/// - Ignore spaces at the start and end of the sign-off.
/// - If it starts with `"Love,"`, skip that part.
/// - The name is everything before the *last* `" from "`, or all of it if
///   there's no `" from "`.
/// - Tidy the name with `clean_name`.
/// - If there's no name left, return `"Unknown"`.
///
/// `"Love, zoë may from Tromsø"` gives `"Zoë May"`.
pub fn extract_name(sign_off: &str) -> String {
    let mut sign: VecDeque<_> = sign_off.split_whitespace().collect();
    let mut extracted_name: Vec<&str> = Vec::new();
    let i = 0;
    let sign_len = sign.len();
    let mut test_str = String::new().as_str();
    while i < sign_len {
        test_str = sign[i];
        //println!("sign i is {:?}", &test_str);
        if test_str.contains("Love,") {
            sign.remove(i).unwrap();
            //println!("now sign is {:?}", &sign);
        } else if test_str.contains(&"From".to_lowercase()) {
            extracted_name.push("Unknown");
            return extracted_name.join("").to_string();
        } else {
            println!("sign is {:?} teststr {:?}", &sign, &test_str);
            let first_name = clean_name(sign[i]);
            if sign.len() > i + 1 {
                extracted_name.push(&first_name);
                let surname = clean_name(sign[i + 1]);
                if surname.contains("From") {
                    return first_name.to_string();
                } else {
                    extracted_name.push(&surname);
                    return extracted_name.join(" ").to_string();
                }
            } else {
                return first_name.to_string();
            }
        }
    }
    "Unknown".to_string()
}

/// Read a whole letter and pull out who it's from.
///
/// The sign-off is the last line of the letter that isn't blank.
/// Use `extract_name` and `extract_town` on it, then `make_record`.
///
/// A letter ending `"Love, zoë may from Tromsø"` gives
/// `"name: Zoë May, town: Tromsø"`.
pub fn read_letter(letter: &str) -> String {
    let mut full_letter = Vec::new();
    //println!("the letter is currently {:?}", &letter);
    if letter.is_empty() {
        return make_record("Unknown", "Unknown");
    }
    for line in letter.split("\n") {
        //for line in std::fs::read_to_string(letter).unwrap().lines() {
        //println!("text is {:?}", &text);
        full_letter.push(line.to_string());
    }
    //println!("fill letter is {:?}", &full_letter);
    let last_part = full_letter
        //.split("\n\n")
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .last()
        .expect("The file had no parts");
    let extracted_name = extract_name(last_part);
    let extracted_town = extract_town(last_part);
    let final_record = make_record(&extracted_name, &extracted_town);
    final_record.to_string()
}
