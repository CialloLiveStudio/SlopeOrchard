use std::collections::BTreeMap;

/// Normalize historical campaign keys on a freshly decoded candidate profile.
/// The caller discards the candidate if the version or key set is invalid.
pub fn migrate_clears(version: &mut u8, clears: &mut BTreeMap<String, u8>) -> bool {
    if *version == 1 {
        if clears
            .keys()
            .any(|k| !["t1", "t2", "t5"].contains(&k.as_str()))
        {
            return false;
        }
        if let Some(best) = clears.remove("t5") {
            clears.insert("t4".into(), best);
        }
        *version = 2;
    }
    if *version == 2 {
        let old = std::mem::take(clears);
        for (key, hp) in old {
            let mapped = match key.as_str() {
                "t1" => "1-1",
                "t2" => "1-2",
                "t3" => "1-4",
                "t4" => "1-9",
                "t5" => "1-10",
                _ => return false,
            };
            clears.insert(mapped.into(), hp);
        }
        *version = 3;
    }
    *version == 3
}
