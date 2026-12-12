//! FormPly3D's licence texts and the third-party licences, built into every program so a single
//! downloaded executable carries them (Help ▸ About ▸ Licences, `formply-cli licences`).
//! THIRD-PARTY-LICENSES.txt lists every registry crate in Cargo.lock; a test keeps the two in step.

pub const LICENSE_MIT: &str = include_str!("../../../LICENSE-MIT");
pub const LICENSE_APACHE: &str = include_str!("../../../LICENSE-APACHE");
pub const NOTICE: &str = include_str!("../../../NOTICE");
pub const THIRD_PARTY: &str = include_str!("../../../THIRD-PARTY-LICENSES.txt");

/// Everything, as one text.
pub fn all() -> String {
    let rule = "=".repeat(80);
    format!(
        "FormPly3D is licensed under the MIT License or the Apache License, Version 2.0, at your option.\n\n{rule}\nNOTICE\n{rule}\n\n{NOTICE}\n{rule}\nLICENSE-MIT\n{rule}\n\n{LICENSE_MIT}\n{rule}\nLICENSE-APACHE\n{rule}\n\n{LICENSE_APACHE}\n{rule}\n{THIRD_PARTY}"
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_licences_are_built_in() {
        assert!(super::LICENSE_MIT.contains("MIT License") && super::LICENSE_APACHE.contains("Apache License"));
        assert!(super::THIRD_PARTY.contains("wgpu") && super::THIRD_PARTY.contains("egui"));
        assert!(super::all().contains("NOTICE"));
    }

    #[test]
    fn every_locked_crate_is_listed() {
        let lock = include_str!("../../../Cargo.lock");
        let field = |block: &str, key: &str| {
            block.lines().find_map(|l| l.strip_prefix(key)).map(|v| v.trim_matches('"').to_owned())
        };
        let locked: Vec<String> = lock
            .split("[[package]]")
            .filter(|block| field(block, "source = ").is_some())
            .filter_map(|block| Some(format!("{} {}  (", field(block, "name = ")?, field(block, "version = ")?)))
            .collect();
        let listed: Vec<&str> = super::THIRD_PARTY.lines().filter(|l| l.contains("  (")).collect();
        let missing: Vec<&String> = locked.iter().filter(|e| !listed.iter().any(|l| l.starts_with(e.as_str()))).collect();
        assert!(missing.is_empty(), "THIRD-PARTY-LICENSES.txt is missing {missing:?}");
        assert_eq!(listed.len(), locked.len(), "THIRD-PARTY-LICENSES.txt lists crates no longer in Cargo.lock");
    }
}
