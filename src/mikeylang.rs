
mod interpreter;

fn main() {
    let input: &str  = concat!(
            "x = 32;\n",
            "y = 24 + (2*2);\n",
            "z = x + y;\n",
            "z;\n"
        ); 

    std::process::exit(0);
}
