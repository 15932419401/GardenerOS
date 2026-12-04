#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    let mut a: u32 = 1;
    let mut b: u32 = 1;
    for _ in 0..20 {
        println!("{}", a);
        let c = a + b;
        a = b;
        b = c;
    }
    0
}
