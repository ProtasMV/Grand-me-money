use std::{io::{self, Write}};
use owo_colors::*;
use rand::RngExt;

const SYS_COLOR: Style = Style::new().fg_rgb::<244, 208, 63>();

const EASY_LUCKY_CHANCE: f64 = 0.75;
const EASY_START_MONEY: u64 = 2500;
const NORMAL_LUCKY_CHANCE: f64 = 0.5;
const NORMAL_START_MONEY: u64 = 750;
const HARD_LUCKY_CHANCE: f64 = 0.25;
const HARD_START_MONEY: u64 = 250;

const EASY_MODIFIER: &str = "easy";
const NORMAL_MODIFIER: &str = "normal";
const HARD_MODIFIER: &str = "hard";

const HARD_TAX: f64 = 0.7;
const HARD_TAX_PERCENT: &str = "30%";

const CHECK_BORDER_MIN: f64 = 0.0;
const CHECK_BORDER_MAX: f64 = 100.0;

fn main() {
    println!("{}", "Welcome to duble my money game!".style(SYS_COLOR));   
    
    loop {        
        println!("1)Play, 2)Rules, 3)Exit");
        
        print!("Mode: ");
        if flush().is_err() {press_to_exit()}
        
        let Ok(mode_choise) = input() else {press_to_exit(); break};
        match mode_choise.to_lowercase().trim() {
            "1"|"play"|"one" => difficult_choise(),
            "2"|"rules"|"two" => {rules(); continue},
            "3"|"exit"|"three" => {exit()}
            _ => {
                println!("invalid input, please try again");
                println!("");
                continue;
            }
        }
        println!();
    }
}

fn difficult_choise() {
    println!("");
        
    println!("1)Easy: start money: {EASY_START_MONEY}, risk of bad luck: 25%");
    println!("difficulty modifier: If you're unlucky your money will be split into two");
    println!("");

    println!("2)Normal: start money: {NORMAL_START_MONEY}, risk of bad luck: 50%");
    println!("difficulty modifier: Just normal difficulty; it is missing");
    println!("");

    println!("3)Hard: start money: {HARD_START_MONEY}, risk of bad luck: 75%");
    println!("difficulty modifier: If you win, you will be deducted 30% of your balance in taxes");
    println!("");

    println!("4)Custom: In this mode, you choose the settings yourself");
    println!("difficulty modifier: You can also choose from preset difficulty modifiers");
    println!("");
        
    loop {
        print!("Mode: ");
        if flush().is_err() {press_to_exit()}
        let Ok(difficult) = input() else {press_to_exit(); break};
        
        let (start_money, lucky_chance, modifier) = match difficult.to_lowercase().trim() {
            "1"|"easy"|"one" => (EASY_START_MONEY, EASY_LUCKY_CHANCE, EASY_MODIFIER.to_string()),
            "2"|"normal"|"two" => (NORMAL_START_MONEY, NORMAL_LUCKY_CHANCE, NORMAL_MODIFIER.to_string()),
            "3"|"hard"|"three" => (HARD_START_MONEY, HARD_LUCKY_CHANCE, HARD_MODIFIER.to_string()),
            "4"|"custom"|"four" => {
                let (start_money, lucky_chance, modifier) = custom();
                (start_money, lucky_chance, modifier)
            },
            _ => {println!("invalid input, please try again"); println!(); continue;}
        };
        
        game(start_money, lucky_chance, &modifier);
        break
    }
}

fn game(start_money: u64, lucky_chance: f64, modifier: &str) {
    loop { 
        println!();

        let mut money = start_money as i64;
        loop {
            let mut rng = rand::rng();
            let lucky = rng.random_bool(lucky_chance);
            
            println!("Money: {money}");
            println!("[DEDUG: {lucky}]");
            print!("Risk or safe? "); 
            if flush().is_err() {press_to_exit()}
            let Ok(user_risk) = input() else {press_to_exit(); break};

            match user_risk.to_lowercase().trim() {
                "1"|"risk"|"one" => {
                    if lucky {double(&mut money)} else {nothing(&mut money, modifier)};
                    println!();
                    if money <= 0 {break} 
                },
                "2"|"safe"|"two" => {safe(money, modifier); break},
                _ => {println!("invalid input, please try again"); println!(); continue;}
            };
        };
        if user_restart() {continue} else {break}
    }
}

fn safe(money: i64, modifier: &str) {
    println!();

    let net_money = tax_money(money as f64, modifier);
    print_profit(net_money, money, modifier);
}

fn tax_money(money: f64, modifier: &str) -> f64 {
    if modifier == HARD_MODIFIER {money * HARD_TAX} else {money}
}

fn print_profit(net_money: f64, money: i64, modifier: &str) {
    println!("Earned: {money}");
    
    if modifier == HARD_MODIFIER {
        println!("Taxes: {money} - {HARD_TAX_PERCENT}");
        println!("Net profit: {net_money}");
        println!();
    }
}

fn double(money: &mut i64)  {
    println!();
    *money *= 2;

    println!("Good news! I double your money");
    println!("Now, your money: {money}");
}

fn nothing(money: &mut i64, modifier: &str) {
    println!();
    *money = lose_money(*money, modifier);

    println!("Bad news! I theft you money");
}

fn lose_money(mut money: i64, modifier: &str) -> i64 {
    money = if modifier == EASY_MODIFIER {money / 2} else {0};
    money
}

fn custom() -> (u64,  f64, String) {
    println!();
    
    let start_money = loop {
        print!("Start money: ");
        if flush().is_err() {press_to_exit()};
        
        let Ok(start_money) = input() else {press_to_exit(); continue};
        let Ok(start_money) = string_to_u64(start_money) else {continue};
        
        break start_money
    };

    let chance_succes = loop {
        print!("Chance of success: ");
        if flush().is_err() {press_to_exit()};
        
        let Ok(chance_success) = input() else {press_to_exit(); continue};
        let Ok(chance_success) = string_to_f64(chance_success) else {continue};
        
        if check_border(chance_success).is_err() {continue}
        let chance_success = chance_parse(chance_success);
        
        break chance_success
    };

    let modifier: String = loop {
        println!();
        
        println!("1)If you're unlucky your money will be split into two ");
        println!("2)Just normal difficulty; it is missing");
        println!("3)If you win, you will be deducted 30% of your balance in taxes");

        print!("Modifier: ");
        if flush().is_err() {press_to_exit()}
        
        let Ok(modifier) = input() else {press_to_exit(); continue};
        let modifier = match modifier.trim() {
            "1"|"one" => EASY_MODIFIER,
            "2"|"two" => NORMAL_MODIFIER,
            "3"|"three" => HARD_MODIFIER,
            _ => {println!("invalid input, please try again"); continue}
        };
        let Ok(modifier) = str_to_string(modifier) else {press_to_exit(); continue};
        
        break modifier
    };

    (start_money, chance_succes, modifier)
}

fn check_border(data: f64) -> Result<(), ()> {
    if data > CHECK_BORDER_MAX {
        println!("The chance of success cannot exceed 100");
        Err(())
    } else if data < CHECK_BORDER_MIN {
        println!("The chance of success cannot be less than 0");
        Err(())
    } else {
        Ok(())
    }
}

fn user_restart() -> bool {
    loop {
        println!("Do you want to restart?");
        print!("1)Yes, 2)No: ");
        if flush().is_err() {press_to_exit()}

        let Ok(user_continue) = input() else {press_to_exit(); continue};
        match user_continue.to_lowercase().trim() {
            "1"|"yes"|"one" => {return true},
            "2"|"no"|"two" => {return false},
            _ => {println!("invalid input, please try again"); continue}            
        }
    }
}

fn chance_parse(data: f64) -> f64 {
    data / 100.0
}

fn string_to_f64(data: String) -> Result<f64, ()> {
    let data: Result<f64, ()> = match data.parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("Something went wrong: {er}"); Err(())}
    };
    data
}

fn str_to_string(data: &str) -> Result<String, ()> {
    let data: Result<String, ()> = match data.parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("Something went wrong: {er}"); Err(())}
    };
    data
}

fn string_to_u64(data: String) -> Result<u64, ()> {
    let data: Result<u64, ()> = match data.trim().parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("Something went wrong: {er}"); Err(())},
    };
    data
}

fn rules() {
    println!("The rules of the game are simple: you deposit an initial amount,
you can take a risk, and you have a 50% chance of doubling your winnings or losing everything.
Trust your intuition, good luck!");

    press_to_continue();
}

fn input() -> Result<String, ()> {
    let mut data = String::new();
    match io::stdin().read_line(&mut data) {
        Ok(_) => Ok(data),
        Err(er) => {println!("Something went wrong: {er}"); Err(())}
    }
}

fn flush() -> Result<(), ()> {
    match io::stdout().flush() {
        Ok(_) => Ok(()),
        Err(er) => {println!("Something went wrong: {er}"); Err(())}
    }
}

fn press_to_exit() {
    println!("Press any key to exit");
    let _ = input();
    exit();
}

fn press_to_continue() {
    println!();
    println!("Press to continue");

    let _ = input();
}

fn exit() {
    std::process::exit(0)
}