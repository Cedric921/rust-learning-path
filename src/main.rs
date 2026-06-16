const TAX_RATE: f64 = 0.08;

fn main() {
    let _apples: i32 = 50;
    let _oranges: i32 = 14 + 6;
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

    // tax calculation
    let income = 5000.0;
    let _tax = income as f64 * TAX_RATE;
    println!("My tax bill is {_tax} dollars. income: {income} and tax rate: {TAX_RATE}");

    #[allow(unused_variables)]
    let name = "Cedric";
}
