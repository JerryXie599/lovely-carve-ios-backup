//! Standalone SVG icons for iOS backup & sysdiagnose plugin and record types.

pub const PLUGIN_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5.5" fill="#1e293b"/><rect x="7" y="4" width="10" height="16" rx="2" fill="none" stroke="#93c5fd" stroke-width="1.8"/><path d="M10.5 6.2h3" stroke="#93c5fd" stroke-width="1.4" stroke-linecap="round"/><circle cx="12" cy="17.2" r="0.9" fill="#93c5fd"/></svg>"##;

const BASIC_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#1e293b"/><rect x="7" y="4" width="10" height="16" rx="2" fill="none" stroke="#60a5fa" stroke-width="1.8"/><circle cx="12" cy="17" r="0.9" fill="#60a5fa"/></svg>"##;
const APP_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#1e293b"/><rect x="5" y="5" width="6" height="6" rx="1.4" fill="#a78bfa"/><rect x="13" y="5" width="6" height="6" rx="1.4" fill="#c4b5fd"/><rect x="5" y="13" width="6" height="6" rx="1.4" fill="#c4b5fd"/><rect x="13" y="13" width="6" height="6" rx="1.4" fill="#8b5cf6"/></svg>"##;
const COMM_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#065f46"/><path d="M5 6.5h14a1.5 1.5 0 0 1 1.5 1.5v7.5A1.5 1.5 0 0 1 19 17H9.5L6 20v-3H5a1.5 1.5 0 0 1-1.5-1.5V8A1.5 1.5 0 0 1 5 6.5z" fill="#34d399"/></svg>"##;
const CONNECT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#0f172a"/><path d="M4.5 9.5a11 11 0 0 1 15 0M7.5 13a6.8 6.8 0 0 1 9 0" fill="none" stroke="#22d3ee" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="18" r="1.4" fill="#22d3ee"/></svg>"##;
const POWER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#14532d"/><rect x="5" y="7.5" width="12.5" height="9" rx="1.5" fill="none" stroke="#4ade80" stroke-width="1.8"/><path d="M18.5 10v4M11.5 9.5 9.5 12h3l-2 2.5" stroke="#4ade80" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/></svg>"##;
const PHOTO_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#4c1d95"/><rect x="4.5" y="5.5" width="15" height="13" rx="2" fill="#ddd6fe"/><circle cx="9.2" cy="9.5" r="1.4" fill="#7c3aed"/><path d="M6 16.5l4-4 3 2.5 2.5-2 3.5 3.5z" fill="#7c3aed"/></svg>"##;
const LOG_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#1e293b"/><path d="M6.5 7.5h11M6.5 12h11M6.5 16.5h7" stroke="#f59e0b" stroke-width="1.8" stroke-linecap="round"/></svg>"##;
const ICLOUD_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#0c4a6e"/><path d="M7.5 17h9.2a3.3 3.3 0 0 0 .3-6.6 4.8 4.8 0 0 0-9.2-1.1A3.6 3.6 0 0 0 7.5 17z" fill="#bae6fd"/></svg>"##;
const AIRDROP_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#1e3a8a"/><path d="M6 15.5a6.8 6.8 0 1 1 12 0M8.5 13.5a3.8 3.8 0 1 1 7 0" fill="none" stroke="#93c5fd" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="14" r="1.3" fill="#ffffff"/></svg>"##;

pub fn for_category(category: &str) -> &'static str {
    match category {
        "bappinfo" => APP_SVG,
        "ccomm" | "iwhatsapp" => COMM_SVG,
        "dconnect" => CONNECT_SVG,
        "epower" | "hios" => POWER_SVG,
        "fphotos" | "fmedia" => PHOTO_SVG,
        "glog" | "ginteraction" => LOG_SVG,
        "jicloud" => ICLOUD_SVG,
        "kairdrop" => AIRDROP_SVG,
        _ => BASIC_SVG,
    }
}
