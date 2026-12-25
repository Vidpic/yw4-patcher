//! What the window and the command line share about the Yo-kai Watch 4 translation.
use nsp_patch::{Error, Format, Info};

/// Written by `mod/patch.py` in the translation's repository.
pub const FORMAT: Format = Format {
    magic: *b"YWPATCH1",
    extension: "yw4patch",
};

/// Suggested name for the finished update.
pub fn file_name(info: &Info) -> String {
    format!("{} DE {}.nsp", info.game, info.version)
}

/// The message for players. The window finds out from "prod.keys" that the keys are to blame.
pub fn german(e: Error) -> String {
    use Error::*;
    match e {
        Cancelled => "Abgebrochen.".into(),
        File(p, e) => format!("{}: {e}", p.display()),
        Read(e) => format!("Lesefehler: {e}"),
        Write(e) => format!("Schreibfehler (genug Platz frei?): {e}"),
        SameFile => "Die neue Datei darf nicht die Update-Datei ersetzen.".into(),
        NotNsp(p) => format!("{} ist keine NSP-Datei.", p.display()),
        NspTruncated => "Die NSP-Datei ist unvollständig.".into(),
        TicketMissing => "In der NSP-Datei fehlt das Ticket.".into(),
        TicketPersonal => "Das Ticket ist an eine Konsole gebunden. Bitte das Update mit einem normalen (common) Ticket dumpen.".into(),
        MetaMissing => "Die Metadaten fehlen in der NSP-Datei.".into(),
        KeyMissing(k) => format!("In der prod.keys fehlt \"{k}\"."),
        WrongKeys => "Die NSP-Datei lässt sich nicht entschlüsseln. Passt die prod.keys?".into(),
        NotPatch(p) => format!("{} ist keine Patch-Datei.", p.display()),
        PatchDamaged => "Die Patch-Datei ist beschädigt. Bitte neu herunterladen.".into(),
        PatchTooNew => "Diese Patch-Datei braucht eine neuere Version des Patchers.".into(),
        WrongUpdate { game, update } => format!("Das ist nicht das originale Update {update} von {game}."),
        UpdateModified => "Die Update-Datei ist beschädigt oder verändert. Bitte neu dumpen.".into(),
        WrongBuild => "Das Programm im Update passt nicht zum Patch.".into(),
        CodeModified => "Das Programm im Update wurde schon verändert.".into(),
        CodeOutside => "Eine Codeänderung liegt außerhalb des Programms.".into(),
        Damaged(what) => format!("Die NSP-Datei ist beschädigt ({what})."),
        Unsupported(what) => format!("Diese NSP-Datei wird nicht unterstützt ({what})."),
        CodeOverlap(a) => format!("Zwei Codeänderungen überschneiden sich bei {a:#x}."),
        BadPath(p) => format!("„{p}“ ist kein gültiger Dateipfad."),
        BadNacp(text) => format!("control.nacp: {text}"),
        BaseMismatch => "Hauptspiel und Update gehören nicht zusammen.".into(),
        BadLevel(n) => format!("Prüfsummen-Ebene {n} ist falsch."),
        BadRange(a, b) => format!("Falsche Prüfsumme zwischen {a:#x} und {b:#x}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window goes back to the keys when a message names "prod.keys".
    #[test]
    fn key_errors_name_the_file() {
        for e in [Error::KeyMissing("header_key".into()), Error::WrongKeys] {
            assert!(german(e).contains("prod.keys"));
        }
        assert!(!german(Error::PatchDamaged).contains("prod.keys"));
    }

    #[test]
    fn wrong_update_names_the_right_one() {
        let e = Error::WrongUpdate {
            game: "Yo-kai Watch 4".into(),
            update: "2.2.0".into(),
        };
        assert_eq!(
            german(e),
            "Das ist nicht das originale Update 2.2.0 von Yo-kai Watch 4."
        );
    }
}
