pub(crate) fn pcode_wmi_moniker_object_type(moniker: &str) -> Option<&'static str> {
    let normalized = moniker.trim().to_ascii_lowercase();
    if !normalized.starts_with("winmgmts:") {
        return None;
    }
    if normalized.contains(":win32_processstartup") {
        return Some("WMI.Win32_ProcessStartup");
    }
    if normalized.contains(":win32_process") {
        return Some("WMI.Win32_Process");
    }
    Some("WMI.Service")
}
