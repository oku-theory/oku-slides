//! Key figures: the value of a `plain(figure: true)` parameter must carry a number.
//!
//! The grammar is the union of the 20 UI locales' scripts and conventions, with no locale
//! input (plan `2026-12-05-key-figure-number`): `lead number tail`, where `lead` holds signs,
//! currency signs and codes, `number` digits of one script joined by group or decimal
//! separators, and `tail` a short unit. Ordinals and a lone zero are refused. Adding a UI
//! locale means extending the tables below. Works on chars only, never on byte offsets.

use oku_slides_i18n::fold;

/// Longest value read, in chars: a longer one is not a figure.
const VALUE_MAX: usize = 64;

/// Longest tail after the number, in chars, once trimmed.
const TAIL_MAX: usize = 16;

/// Signs and marks a figure may start with.
const SIGNS: &[char] = &['+', '-', '−', '±', '~', '≈', '∼', '<', '>', '≤', '≥', '×', '%'];

/// Currency signs a figure may start with.
const CURRENCIES: &[char] =
    &['$', '€', '£', '¥', '₹', '₩', '₽', '₺', '৳', '₫', '₪', '฿', '¢', '₦', '₱', '₴', '₸', '₼', '﷼'];

/// ISO 4217 codes a figure may start with, before a space or a digit (`CHF 12`, `EUR1.2M`).
const CODES: &[&str] = &[
    "AED", "ARS", "AUD", "BDT", "BRL", "CAD", "CHF", "CLP", "CNY", "COP", "CZK", "DKK", "EGP", "EUR", "GBP", "HKD",
    "HUF", "IDR", "ILS", "INR", "JPY", "KRW", "KZT", "MXN", "MYR", "NGN", "NOK", "NZD", "PEN", "PHP", "PLN", "RUB",
    "SAR", "SEK", "SGD", "THB", "TRY", "TWD", "UAH", "USD", "VND", "ZAR",
];

/// First char of each decimal digit script read: ASCII, Arabic-Indic, extended Arabic-Indic
/// (Persian, Urdu), Devanagari, Bengali, Thai, full-width.
const DIGIT_ZEROS: &[char] = &['0', '\u{0660}', '\u{06F0}', '\u{0966}', '\u{09E6}', '\u{0E50}', '\u{FF10}'];

/// Group or decimal separators, one between two digits.
const SEPARATORS: &[char] =
    &['.', ',', '\'', '’', ' ', '\u{00A0}', '\u{202F}', '\u{066B}', '\u{066C}', '\u{FF0C}', '\u{FF0E}'];

/// Ordinal markers glued to the digits, per locale group, compared folded (`fold`). A lone
/// `.` (de, pl, tr) is handled apart.
const ORDINALS: &[&[&str]] = &[
    &["st", "nd", "rd", "th"],                       // en
    &["er", "re", "e", "ère", "ème", "nde"],         // fr
    &["º", "ª"],                                     // es, pt, it
    &["ste", "de"],                                  // nl
    &["-й", "-я", "-е", "-го", "-ий", "-га"],        // ru, uk
    &["वाँ", "वां", "वीं", "वें"],                        // hi
    &["ম", "য়", "র্থ", "ষ্ঠ", "তম", "লা"],              // bn
    &["位", "番目", "番", "째", "번째", "위", "등"], // ja, zh, ko
];

/// Whether `text` may be the value of a key figure: empty, or a number with an optional
/// lead and a short tail, not an ordinal nor a lone zero.
pub(crate) fn is_figure(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return true;
    }
    let chars: Vec<char> = text.chars().take(VALUE_MAX + 1).collect();
    if chars.len() > VALUE_MAX {
        return false;
    }
    let start = lead_end(&chars);
    let Some((end, zero)) = number(&chars, start) else { return false };
    let rest = &chars[end..];
    let tail = rest.iter().collect::<String>();
    if tail.trim().chars().count() > TAIL_MAX || is_ordinal(rest) {
        return false;
    }
    !(zero && start == 0 && tail.trim().is_empty())
}

/// Index of the first char after the lead (signs, currencies, codes and spaces between).
fn lead_end(chars: &[char]) -> usize {
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c.is_whitespace() || SIGNS.contains(&c) || CURRENCIES.contains(&c) {
            i += 1;
            continue;
        }
        let caps = chars[i..].iter().take_while(|c| c.is_ascii_uppercase()).count();
        let next = chars.get(i + caps);
        let glued_dollar = (1..=3).contains(&caps) && next == Some(&'$');
        let code = caps == 3 && next.is_some_and(|&c| c.is_whitespace() || digit(c).is_some()) && {
            let word: String = chars[i..i + caps].iter().collect();
            CODES.contains(&word.as_str())
        };
        if !(glued_dollar || code) {
            break;
        }
        i += caps;
    }
    i
}

/// The script and value of a decimal digit.
fn digit(c: char) -> Option<(usize, u32)> {
    DIGIT_ZEROS.iter().enumerate().find_map(|(script, &zero)| {
        let value = u32::from(c).checked_sub(u32::from(zero)).filter(|v| *v <= 9)?;
        Some((script, value))
    })
}

/// End of the number starting at `start`, and whether all its digits are zero; `None` when
/// no digit starts there or two scripts mix.
fn number(chars: &[char], start: usize) -> Option<(usize, bool)> {
    let (script, _) = digit(*chars.get(start)?)?;
    let mut zero = true;
    let mut i = start;
    while let Some(&c) = chars.get(i) {
        match digit(c) {
            Some((s, v)) if s == script => {
                zero &= v == 0;
                i += 1;
            }
            Some(_) => return None,
            None if SEPARATORS.contains(&c) => match chars.get(i + 1).copied().and_then(digit) {
                Some((s, _)) if s == script => i += 1,
                Some(_) => return None,
                None => break,
            },
            None => break,
        }
    }
    Some((i, zero))
}

/// Whether `rest`, the text right after the digits, starts with an ordinal marker glued to
/// them, followed by its end or a char that is not alphanumeric.
fn is_ordinal(rest: &[char]) -> bool {
    match rest {
        [] => false,
        [c, ..] if c.is_whitespace() => false,
        ['.'] => true,
        ['.', c, ..] => c.is_whitespace(),
        _ => {
            let folded = fold(&rest.iter().collect::<String>());
            ORDINALS.iter().copied().flatten().any(|m| {
                let marker = fold(m);
                folded
                    .strip_prefix(&marker)
                    .is_some_and(|after| !after.chars().next().is_some_and(char::is_alphanumeric))
            })
        }
    }
}

#[cfg(test)]
#[path = "figure_tests.rs"]
mod figure_tests;
