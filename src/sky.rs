//! The time of day, counted in hours since the midnight before the run began.

/// 0 at night, 1 in full daylight. The winter sun is up for about eight hours.
pub fn daylight(hour: f32) -> f32 {
    let ease = |from: f32, to: f32, at: f32| {
        let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let hour = hour.rem_euclid(24.0);
    ease(7.0, 9.5, hour) * (1.0 - ease(15.0, 17.5, hour))
}

/// What a clock shows, as "14:20".
pub fn clock(hour: f32) -> String {
    let minutes = (hour.rem_euclid(24.0) * 6.0) as u32 * 10;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// The part of the day in one word.
pub fn part_of_day(hour: f32) -> &'static str {
    match (daylight(hour), hour.rem_euclid(24.0) < 12.0) {
        (0.7.., _) => "day",
        (0.05.., true) => "dawn",
        (0.05.., false) => "dusk",
        _ => "night",
    }
}
