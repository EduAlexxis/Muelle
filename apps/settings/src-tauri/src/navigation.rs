//! One-shot navigation from the Dock, shared by new and existing Settings windows.
use std::sync::atomic::{AtomicBool, Ordering};

pub const WEATHER_ARG: &str = "--weather";
pub const EVENT: &str = "settings-navigation";

pub struct Navigation(AtomicBool);

impl Navigation {
    pub fn new(weather: bool) -> Self {
        Self(AtomicBool::new(weather))
    }

    pub fn request_weather(&self) {
        self.0.store(true, Ordering::Release);
    }

    fn take(&self) -> Option<&'static str> {
        self.0.swap(false, Ordering::AcqRel).then_some("weather")
    }
}

#[tauri::command]
pub fn settings_target(navigation: tauri::State<'_, Navigation>) -> Option<&'static str> {
    navigation.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_survives_window_startup_and_is_consumed_once() {
        let navigation = Navigation::new(true);
        assert_eq!(navigation.take(), Some("weather"));
        assert_eq!(navigation.take(), None);
        navigation.request_weather();
        navigation.request_weather();
        assert_eq!(navigation.take(), Some("weather"));
        assert_eq!(navigation.take(), None);
    }
}
