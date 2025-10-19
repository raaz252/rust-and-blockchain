
fn main() {
    println!("Hello, world!");
    println!("{}", is_even(32));
}

fn is_even(num: i32)->bool{
    return num % 2 == 0;
}