use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Scale {
    Celsius,
    Fahrenheit,
    Kelvin,
    Length(f64), // Faktor dalam mikrometer agar semua konstanta berupa bilangan bulat
}

pub struct Unit {
    name: &'static str,
    symbol: &'static str,
    scale: Scale,
}

impl Unit {
    const fn new(name: &'static str, symbol: &'static str, scale: Scale) -> Self {
        Self {
            name,
            symbol,
            scale,
        }
    }

    fn category(&self) -> &'static str {
        match self.scale {
            Scale::Length(_) => "panjang",
            _ => "suhu",
        }
    }

    fn find(name: &str, role: &str) -> Result<&'static Unit, String> {
        UNITS
            .iter()
            .find(|unit| unit.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("Satuan {role} '{name}' tidak dikenali."))
    }
}

pub const UNITS: [Unit; 7] = [
    Unit::new("celsius", "°C", Scale::Celsius),
    Unit::new("fahrenheit", "°F", Scale::Fahrenheit),
    Unit::new("kelvin", "K", Scale::Kelvin),
    Unit::new("cm", "cm", Scale::Length(10_000.0)),
    Unit::new("inch", "inch", Scale::Length(25_400.0)),
    Unit::new("km", "km", Scale::Length(1_000_000_000.0)),
    Unit::new("miles", "miles", Scale::Length(1_609_344_000.0)),
];

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.category(), self.name)
    }
}

fn calculate(from: &Unit, to: &Unit, value: f64) -> Result<f64, String> {
    use Scale::*;
    let result = match (from.scale, to.scale) {
        (a, b) if a == b => value,
        (Length(a), Length(b)) => value * (a / b),
        (Celsius, Fahrenheit) => value * 1.8 + 32.0,
        (Fahrenheit, Celsius) => (value - 32.0) / 1.8,
        (Celsius, Kelvin) => value + 273.15,
        (Kelvin, Celsius) => value - 273.15,
        (Fahrenheit, Kelvin) => (value + 459.67) / 1.8,
        (Kelvin, Fahrenheit) => value * 1.8 - 459.67,
        _ => {
            return Err(format!(
                "Tidak dapat mengonversi satuan yang berbeda kategori: {from} → {to}"
            ))
        }
    };
    if !result.is_finite() {
        return Err("Hasil konversi di luar rentang angka.".into());
    }
    Ok(result)
}

fn format_value(value: f64, scale: Scale, is_result: bool) -> String {
    let temperature = !matches!(scale, Scale::Length(_));
    let mut text = value.to_string();
    // Pertahankan desimal pendek yang eksak, misalnya 1 miles = 1.609344 km.
    // Untuk desimal panjang, tampilkan setidaknya enam angka signifikan.
    if is_result
        && text
            .split_once('.')
            .is_some_and(|(_, digits)| digits.len() > 10)
    {
        let decimals = if temperature { 10 } else { 4 };
        let precision = decimals.max(5 - value.abs().log10().floor() as i32) as usize;
        let rounded = format!("{value:.precision$}");
        text = rounded
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned();
    }
    if temperature && !text.contains('.') {
        text.push_str(".0");
    }
    text
}

pub fn convert(from: &str, to: &str, value: f64) -> Result<String, String> {
    let from = Unit::find(from, "asal")?;
    let to = Unit::find(to, "tujuan")?;
    if !value.is_finite() {
        return Err("Nilai harus berupa angka yang terbatas.".into());
    }
    let result = calculate(from, to, value)?;
    Ok(format!(
        "{} {} = {} {}",
        format_value(value, from.scale, false),
        from.symbol,
        format_value(result, to.scale, from.scale != to.scale),
        to.symbol
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_equivalents(values: &[(&str, f64)]) {
        for &(from, input) in values {
            for &(to, expected) in values {
                let source = Unit::find(from, "asal").unwrap();
                let target = Unit::find(to, "tujuan").unwrap();
                let actual = calculate(source, target, input).unwrap();
                assert!((actual - expected).abs() < 1e-9, "{from} → {to}: {actual}");
            }
        }
    }

    #[test]
    fn all_temperature_pairs() {
        check_equivalents(&[("celsius", 0.0), ("fahrenheit", 32.0), ("kelvin", 273.15)]);
        check_equivalents(&[
            ("celsius", 100.0),
            ("fahrenheit", 212.0),
            ("kelvin", 373.15),
        ]);
        check_equivalents(&[
            ("celsius", -273.15),
            ("fahrenheit", -459.67),
            ("kelvin", 0.0),
        ]);
    }

    #[test]
    fn all_length_pairs() {
        check_equivalents(&[
            ("miles", 1.0),
            ("km", 1.609344),
            ("inch", 63360.0),
            ("cm", 160934.4),
        ]);
    }

    #[test]
    fn rejects_cross_category_conversions_in_both_directions() {
        for from in &UNITS {
            for to in &UNITS {
                if from.category() != to.category() {
                    let error = convert(from.name, to.name, 1.0).unwrap_err();
                    assert!(error.contains(&format!("{from} → {to}")));
                }
            }
        }
    }
}
