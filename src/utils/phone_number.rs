use crate::utils::country::Country;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhoneFormat {
    pub max_digits: usize,
    pub placeholder: &'static str,
}

impl PhoneFormat {
    pub fn for_country(country: Country) -> Self {
        match country {
            Country::UnitedStatesOfAmerica | Country::Canada => Self {
                max_digits: 10,
                placeholder: "(555) 000-0000",
            },
            Country::UnitedKingdom => Self {
                max_digits: 10,
                placeholder: "07700 900000",
            },
            Country::France => Self {
                max_digits: 9,
                placeholder: "06 12 34 56 78",
            },
            Country::Germany => Self {
                max_digits: 11,
                placeholder: "0151 12345678",
            },
            Country::Australia => Self {
                max_digits: 9,
                placeholder: "0412 345 678",
            },
            Country::Japan => Self {
                max_digits: 11,
                placeholder: "090-1234-5678",
            },
            Country::China => Self {
                max_digits: 11,
                placeholder: "138 0013 8000",
            },
            Country::India => Self {
                max_digits: 10,
                placeholder: "98765 43210",
            },
            Country::Brazil => Self {
                max_digits: 11,
                placeholder: "(11) 91234-5678",
            },
            Country::Mexico => Self {
                max_digits: 10,
                placeholder: "55 1234 5678",
            },
            _ => Self {
                max_digits: 12,
                placeholder: "000 000 0000",
            },
        }
    }

    pub fn placeholder(&self) -> &'static str {
        self.placeholder
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PhoneNumber {
    digits: String,
}

impl PhoneNumber {
    pub fn new(raw: &str, max_digits: usize) -> Self {
        let digits: String = raw
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(max_digits)
            .collect();
        Self { digits }
    }

    pub fn format(&self, country: Country) -> String {
        match country {
            Country::UnitedStatesOfAmerica | Country::Canada => {
                let d = &self.digits;
                match d.len() {
                    0 => String::new(),
                    1..=3 => format!("({})", d),
                    4..=6 => format!("({}) {}", &d[..3], &d[3..]),
                    _ => format!("({}) {}-{}", &d[..3], &d[3..6], &d[6..]),
                }
            }
            _ => self.digits.clone(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.digits.is_empty()
    }

    pub fn raw(&self) -> &str {
        &self.digits
    }
}
