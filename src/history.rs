use std::fs;
use std::io::{ErrorKind, Write};

const PATH: &str = "conversion.json";

pub fn load() -> Result<Vec<String>, String> {
    match fs::read_to_string(PATH) {
        Ok(data) => serde_json::from_str(&data)
            .map_err(|err| format!("Format riwayat di {PATH} tidak valid: {err}")),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(format!("Gagal membaca {PATH}: {err}")),
    }
}

pub fn save(result: &str) -> Result<(), String> {
    let mut entries = load()?;
    entries.push(result.to_owned());

    // Ganti berkas lama hanya setelah seluruh JSON berhasil ditulis.
    let data = serde_json::to_vec_pretty(&entries)
        .map_err(|err| format!("Gagal menulis {PATH}: {err}"))?;
    let tmp = format!(".{PATH}.{}.tmp", std::process::id());
    let mut file = fs::File::create_new(&tmp)
        .map_err(|err| format!("Gagal membuat berkas sementara untuk {PATH}: {err}"))?;
    let written = file.write_all(&data);
    drop(file);
    if let Err(err) = written.and_then(|_| fs::rename(&tmp, PATH)) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Gagal menyimpan {PATH}: {err}"));
    }
    Ok(())
}
