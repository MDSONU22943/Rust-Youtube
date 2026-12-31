fn main() {
    // let a = -10;
    // let b:i32 = 10;
    // let c: u32 =100;
    // println!("{a}");
    // println!("{b}");
    // println!("{c}");

    // let height =1.75;
    // println!("{height}");

    // let is_ready = true;
    // let is_max= false;
    // println!("{is_ready}");

    let person : (&str, u8, bool) = ("Alice", 30, true);

    let name= person.0;
    let age = person.1;
    let is_student = person.2;

    println!("Name: {name}, Age: {age}, Is Student: {is_student}");



}
