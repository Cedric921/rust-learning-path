fn main() {
    let _apples = 50;
    let _oranges = 14 + 6;
    let fruits = _apples + _oranges;

    let mut gym_reps = 10;

    // interpolation
    println!("I have {fruits} fruits in my garden.");
    println!("My garden has {_apples} apples and {_oranges} oranges.");
    println!("I do {gym_reps} reps at the gym every day.");

    // mutable
    gym_reps = 60;
    println!("I do {gym_reps} reps at the gym every day.");

    // variables shadowing
    let _grams_of_protein = "100.345";
    let _grams_of_protein = 678;
    println!("I consume {_grams_of_protein} grams of protein every day.");
}
