//! Countries where a project hides the exchange option.

/// A word in the list that stands for every code in [`EUROPE`].
pub const EUROPE_GROUP: &str = "EUROPE";

/// Europe, with the territories of EU members that have their own code.
const EUROPE: &[&str] = &[
    "AD", "AL", "AT", "AX", "BA", "BE", "BG", "BY", "CH", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FO", "FR", "GB", "GF", "GG", "GI",
    "GP", "GR", "HR", "HU", "IE", "IM", "IS", "IT", "JE", "LI", "LT", "LU", "LV", "MC", "MD", "ME", "MF", "MK", "MQ", "MT", "NL", "NO",
    "PL", "PT", "RE", "RO", "RS", "RU", "SE", "SI", "SJ", "SK", "SM", "UA", "VA", "XK", "YT",
];

const OTHERS: &[&str] = &[
    "AE", "AF", "AG", "AI", "AM", "AO", "AQ", "AR", "AS", "AU", "AW", "AZ", "BB", "BD", "BF", "BH", "BI", "BJ", "BL", "BM", "BN", "BO",
    "BQ", "BR", "BS", "BT", "BV", "BW", "BZ", "CA", "CC", "CD", "CF", "CG", "CI", "CK", "CL", "CM", "CN", "CO", "CR", "CU", "CV", "CW",
    "CX", "DJ", "DM", "DO", "DZ", "EC", "EG", "EH", "ER", "ET", "FJ", "FK", "FM", "GA", "GD", "GE", "GH", "GL", "GM", "GN", "GQ", "GS",
    "GT", "GU", "GW", "GY", "HK", "HM", "HN", "HT", "ID", "IL", "IN", "IO", "IQ", "IR", "JM", "JO", "JP", "KE", "KG", "KH", "KI", "KM",
    "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC", "LK", "LR", "LS", "LY", "MA", "MG", "MH", "ML", "MM", "MN", "MO", "MP", "MR",
    "MS", "MU", "MV", "MW", "MX", "MY", "MZ", "NA", "NC", "NE", "NF", "NG", "NI", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PM", "PN", "PR", "PS", "PW", "PY", "QA", "RW", "SA", "SB", "SC", "SD", "SG", "SH", "SL", "SN", "SO", "SR", "SS", "ST",
    "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO", "TR", "TT", "TV", "TW", "TZ", "UG", "UM",
    "US", "UY", "UZ", "VC", "VE", "VG", "VI", "VN", "VU", "WF", "WS", "YE", "ZA", "ZM", "ZW",
];

/// The upper-case form of a country code, or `None` for anything else (`XX` for unknown, `T1` for Tor).
pub fn code(s: &str) -> Option<&'static str> {
    let s = s.trim();
    EUROPE.iter().chain(OTHERS).find(|c| c.eq_ignore_ascii_case(s)).copied()
}

/// The entries of a list that an admin typed. The error names the first entry that is not a country.
pub fn parse(list: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for entry in list.split([',', ' ', '\n', '\r', '\t']).filter(|e| !e.is_empty()) {
        let name = match entry.eq_ignore_ascii_case(EUROPE_GROUP) {
            true => EUROPE_GROUP,
            false => code(entry).ok_or_else(|| entry.chars().take(20).collect::<String>())?,
        };
        if !out.iter().any(|o| o == name) {
            out.push(name.to_string());
        }
    }
    Ok(out)
}

/// True when a visitor from `country` must not see the option. A visitor from an unknown country is
/// hidden too: the list is a promise to the exchange, and a guess would break it.
pub fn hidden(list: &[String], country: Option<&str>) -> bool {
    if list.is_empty() {
        return false;
    }
    let Some(country) = country.and_then(code) else { return true };
    list.iter().any(|entry| if entry == EUROPE_GROUP { EUROPE.contains(&country) } else { entry == country })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_listed_once() {
        let mut all: Vec<&str> = EUROPE.iter().chain(OTHERS).copied().collect();
        assert!(all.iter().all(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase())));
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
        assert_eq!(n, 250, "the 249 codes of ISO 3166-1, and XK");
        let eu = "AT BE BG CY CZ DE DK EE ES FI FR GR HR HU IE IT LT LU LV MT NL PL PT RO SE SI SK";
        assert!(eu.split(' ').chain(["IS", "LI", "NO", "CH", "GB"]).all(|c| EUROPE.contains(&c)));
    }

    #[test]
    fn a_list_takes_codes_and_europe() {
        assert_eq!(parse("us, Europe  ca,US").unwrap(), ["US", "EUROPE", "CA"]);
        assert!(parse(" , ").unwrap().is_empty());
        assert_eq!(parse("us, uk").unwrap_err(), "uk");
        assert_eq!(parse("EU").unwrap_err(), "EU");
    }

    #[test]
    fn hidden_in_listed_and_unknown_countries() {
        let list = parse("europe, us").unwrap();
        for c in ["DE", "fr", "GB", "US"] {
            assert!(hidden(&list, Some(c)), "{c}");
        }
        assert!(!hidden(&list, Some("BR")));
        for unknown in [None, Some("XX"), Some("T1"), Some("")] {
            assert!(hidden(&list, unknown), "{unknown:?}");
            assert!(!hidden(&[], unknown), "no list hides nothing");
        }
    }
}
