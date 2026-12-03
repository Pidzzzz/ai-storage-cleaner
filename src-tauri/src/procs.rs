use sysinfo::System;

pub fn running(names: &[String]) -> bool {
    if names.is_empty() {
        return false;
    }
    let mut sys = System::new_all();
    sys.refresh_all();
    sys.processes().values().any(|p| {
        let name = p.name().to_string_lossy();
        names.iter().any(|want| name.eq_ignore_ascii_case(want))
    })
}
