fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    let condition = false;
    let x = if condition { 5 } else { 6 };

    println!("The value of x is {x}");
}
