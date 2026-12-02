use laravel::time::Dates;

/// The current date and time, such as `2026-12-02 14:30:05`.
pub fn date_time() -> String {
    laravel::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// The current time of day, such as `14:30:05`.
pub fn time() -> String {
    laravel::now().format("%H:%M:%S").to_string()
}
