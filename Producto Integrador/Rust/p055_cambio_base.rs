// Problema 55
// Base 10 a otra base menor que 10.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numero Base 10: ").parse().unwrap();
    let b: i32 = leer("Convertir a base: ").parse().unwrap();
    let mut i = 0;
    let mut r = 0;

    while n > 0 {
        let d = n % b;
        n /= b;
        i = i * 10 + d;
    }
    // voltear los digitos
    while i > 0 {
        let d = i % 10;
        i /= 10;
        r = r * 10 + d;
    }

    println!();
    println!("Resultado: {}", r);
}
