#![allow(unused)]
use obfstr::obfstr;
use std::sync::LazyLock;

pub static BACKEND_URL: LazyLock<String> = LazyLock::new(|| {
    obfstr!("https://mobile.vultomp.com").to_string()
});

pub const USE_CURL_SYMBOL: bool = true; // disable this if 18.40+
pub const USE_EOS: bool = false; // enable this if 22+
pub const BYPASS_SSL: bool = false; // idk why u will use this its js for debugging with fiddler

// Partyhub shit
pub static LOGIN_URL: LazyLock<String> = LazyLock::new(|| {
    obfstr!("https://mobile.vultomp.com/mobile/login").to_string()
});

pub static REGISTER_URL: LazyLock<String> = LazyLock::new(|| {
    obfstr!("https://mobile.vultomp.com/mobile/login").to_string()
});
