use std::fs;
use std::path::Path;
use std::process::Command;

fn run(dir: &Path, args: &[&str], code: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_unitconv"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let bytes = if code == 0 {
        output.stdout
    } else {
        output.stderr
    };
    String::from_utf8(bytes).unwrap().trim().to_owned()
}

fn convert(dir: &Path, from: &str, to: &str, value: &str, code: i32) -> String {
    run(
        dir,
        &["convert", "--from", from, "--to", to, "--value", value],
        code,
    )
}

#[test]
fn list_shows_all_units_in_order() {
    let list = run(Path::new("."), &["list"], 0);
    let expected = [
        "Satuan yang didukung:",
        "",
        "1. [suhu] celsius",
        "2. [suhu] fahrenheit",
        "3. [suhu] kelvin",
        "4. [panjang] cm",
        "5. [panjang] inch",
        "6. [panjang] km",
        "7. [panjang] miles",
    ];
    assert_eq!(list, expected.join("\n"));
}

#[test]
fn history_persists_only_successful_conversions() {
    let dir = std::env::temp_dir().join(format!("unitconv-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("conversion.json");
    assert!(run(&dir, &["history"], 0).contains("Belum ada konversi"));
    let examples = [
        ("celsius", "fahrenheit", "100", "100.0 °C = 212.0 °F"),
        ("kelvin", "celsius", "273.15", "273.15 K = 0.0 °C"),
        ("cm", "km", "16000", "16000 cm = 0.16 km"),
        ("cm", "inch", "100", "100 cm = 39.3701 inch"),
        ("cm", "km", "16231", "16231 cm = 0.16231 km"),
        ("miles", "km", "1", "1 miles = 1.609344 km"),
        ("fahrenheit", "celsius", "-40", "-40.0 °F = -40.0 °C"),
    ];
    let mut expected = Vec::new();
    for (from, to, value, result) in examples {
        assert_eq!(convert(&dir, from, to, value, 0), result);
        expected.push(result);
    }

    assert!(convert(&dir, "kelvi", "celsius", "100", 1).contains("asal 'kelvi'"));
    assert!(convert(&dir, "inch", "meter", "1", 1).contains("tujuan 'meter'"));
    assert!(convert(&dir, "cm", "celsius", "87", 1).contains("[panjang] cm → [suhu] celsius"));
    assert!(convert(&dir, "km", "cm", "NaN", 1).contains("angka"));
    assert!(convert(&dir, "km", "cm", "abc", 2).contains("--value"));

    let saved: Vec<String> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved, expected);
    let history = run(&dir, &["history"], 0);
    for (i, result) in expected.iter().enumerate() {
        assert!(history.contains(&format!("{}. {result}", i + 1)));
    }

    fs::write(&path, "{").unwrap();
    assert!(convert(&dir, "km", "cm", "1", 1).contains("conversion.json"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
