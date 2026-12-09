//! Prints a greeting under a banner.

const BANNER: &str = "=== hello-cli 0.1 ===";

struct Options {
    name: String,
    loud: bool,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        name: "world".to_owned(),
        loud: false,
    };
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--name" => options.name = args.next().ok_or("--name needs a value")?,
            "--loud" => options.loud = true,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(options)
}

fn main() {
    let options = match parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("error: {message}");
            std::process::exit(2);
        }
    };
    println!("{BANNER}");
    let greeting = format!("Hello, {}!", options.name);
    if options.loud {
        println!("{}", greeting.to_uppercase());
    } else {
        println!("{greeting}");
    }
}
