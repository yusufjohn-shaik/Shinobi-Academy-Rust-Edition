struct Shinobi {
    name: String,
    xp: u32,
    chakra: u32,
    rank: String,
}
fn get_user_input(prompt: &str) -> String {
    use std::io::{self, Write};
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
fn register_shinobi()->Shinobi
{
    Shinobi{
        name : get_user_input("Enter name: "),
        xp : get_user_input("enter xp: ").parse().unwrap_or(0),
        chakra : get_user_input("enter chakra: ").parse().unwrap_or(0),
        rank : get_user_input("enter rank: "),
    }
}
fn display_shinobi(s: &Shinobi)
{
    println!("name: {}",s.name);
    println!("xp: {}",s.xp);
    println!("Chakra: {}",s.chakra);
    println!("rank: {}",s.rank);
}
fn main() {
    let mut shinobi = Shinobi {
    name: String::new(),
    xp: 0,
    chakra: 0,
    rank: String::new(),
    };
    let mut registered = false;

    loop {
        println!("Welcome to the Shinobi Registration System!");
        println!("Please select an option:");
        println!("1. Register a new Shinobi");
        println!("2. Display registered Shinobi");
        println!("3. Exit");
        let choice = get_user_input("Enter your choice: ");
        if choice == "1" {
            shinobi = register_shinobi();
            registered = true;
        } else if choice == "2" {
            if registered {
                display_shinobi(&shinobi);
            } else {
                println!("No Shinobi registered yet.");
            }
        } else if choice == "3" {
            println!("Exiting the system. Goodbye!");
            break;
        }
        else 
        {
            println!("invalid option");
        }
    }
}