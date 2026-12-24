use nsp_patch::{Keys, Profile, find};
use std::io::Write;
use std::path::PathBuf;
use yw4_patch::{FORMAT, file_name, german};

const HELP: &str = "Aufruf:
  yw4-patch UPDATE.nsp [--keys prod.keys] --patch DATEI.yw4patch [--out ZIEL.nsp]
  yw4-patch profile --base SPIEL.nsp --update UPDATE.nsp --out PROFIL.json.gz [--keys prod.keys]
  yw4-patch verify --base SPIEL.nsp --update UPDATE.nsp [--keys prod.keys]";

fn run() -> Result<(), String> {
    let mut opts: std::collections::HashMap<String, PathBuf> = Default::default();
    let mut free = Vec::new();
    let mut it = std::env::args_os().skip(1);
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("-h" | "--help") => {
                println!("{HELP}");
                return Ok(());
            }
            Some(o) if o.starts_with("--") => {
                opts.insert(
                    o[2..].into(),
                    it.next()
                        .ok_or(format!("{o} braucht einen Wert\n{HELP}"))?
                        .into(),
                );
            }
            _ => free.push(PathBuf::from(a)),
        }
    }
    let command = free
        .first()
        .and_then(|f| f.to_str())
        .filter(|f| ["profile", "verify"].contains(f))
        .map(str::to_string);
    let known: &[&str] = if command.is_some() {
        &["base", "update", "out", "keys"]
    } else {
        &["keys", "patch", "out"]
    };
    if let Some(o) = opts.keys().find(|o| !known.contains(&o.as_str())) {
        return Err(format!("Unbekannte Option --{o}\n{HELP}"));
    }
    let keys_path = || {
        opts.get("keys")
            .cloned()
            .or_else(find::keys)
            .ok_or("Keine prod.keys gefunden, bitte mit --keys angeben".to_string())
    };
    if let Some(c) = command {
        let keys = Keys::load(&keys_path()?).map_err(german)?;
        let get = |k: &str| {
            opts.get(k)
                .map(PathBuf::as_path)
                .ok_or(format!("--{k} fehlt\n{HELP}"))
        };
        return match c.as_str() {
            "profile" => {
                let out = get("out")?;
                Profile::new(get("base")?, get("update")?, &keys)
                    .and_then(|p| p.save(out).map(|_| p.counts()))
                    .map(|n| println!("{} Dateien, {} Verweise", n.files, n.segments))
            }
            _ => nsp_patch::verify(get("base")?, get("update")?, &keys)
                .map(|n| println!("Alle Prüfsummen stimmen, {} Dateien", n.files)),
        }
        .map_err(german);
    }
    let patch_path = opts
        .get("patch")
        .cloned()
        .or_else(|| find::patch(FORMAT.extension))
        .ok_or("--patch fehlt")?;
    let patch = FORMAT.open(&patch_path).map_err(german)?;
    let i = &patch.info;
    println!(
        "{} – Version {}\nGebraucht wird das originale Update {}.\n",
        i.game, i.version, i.update_name
    );
    let update = match free.len() {
        1 => free.remove(0),
        _ => return Err(format!("Bitte genau eine Datei angeben.\n{HELP}")),
    };
    let keys = Keys::load(&keys_path()?).map_err(german)?;
    let target = match opts.get("out") {
        Some(p) => p.clone(),
        None => update.with_file_name(file_name(i)),
    };
    if target.exists() {
        return Err(format!(
            "{} gibt es schon. Bitte erst löschen oder umbenennen.",
            target.display()
        ));
    }
    let mut last = u64::MAX;
    let written = patch.apply(&update, &keys, &target, &mut |a, b| {
        let p = a * 100 / b;
        if p != last {
            last = p;
            print!("\rSchreibe die neue Update-Datei … {p} %");
            let _ = std::io::stdout().flush();
        }
        Ok(())
    });
    written.map_err(german)?;
    println!(
        "\n\nFertig und geprüft:\n{}\n\nInstalliere diese Datei statt des originalen Updates.",
        target.display()
    );
    Ok(())
}

fn main() {
    let result = run();
    if let Err(e) = &result {
        eprintln!("\nFehler: {e}");
    }
    std::process::exit(result.is_err() as i32);
}
