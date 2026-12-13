use std::io;

fn main() {
    let x = 5;
    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is {x}");
    }

    println!("The value of x is {x}");

    let tup: (i32, f64, u8) = (500, 2.8, 1);
    let (_x, y, _z) = tup;
    println!("The value of y is {y}");

    let a: [i32; 5] = [0, 1, 2, 3, 4];
    println!("{}", a[1]);

    println!("Please enter an array index!");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Indexed entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}
