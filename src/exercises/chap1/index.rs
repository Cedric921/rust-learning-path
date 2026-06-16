const TOUCHDOWN_POINTS: i32 = 6;

fn main() {
    let season: &str = "summer";

    let mut points_scored: i32 = 28;
    points_scored = 35;

    let event_time: &str = "06:00";
    let event_time: i32 = 6;

    println!(
        "Event time: {0}, i like the {2} season and scored {1} points",
        event_time, points_scored, season,
    );

    #[allow(unused_must_use)]
    let favorite_beverage: &str = "beer";
}
