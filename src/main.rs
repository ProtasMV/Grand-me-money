use std::{io::{self, Write}};
use owo_colors::*;
use rand::RngExt;
use rand::seq::IndexedRandom;

//TODO! убрать отладку и зедлать что бы рандом был уже после решение risk

//colors
const SYS_COLOR: Style = Style::new().fg_rgb::<244, 208, 63>();
const BG_COLOR: Style = Style::new().fg_rgb::<160, 135, 40>();
const CORRECT_COLOR: Style = Style::new().fg_rgb::<98, 168, 57>();
const WRONG_COLOR: Style = Style::new().red();

//start capital
const EASY_START_MONEY: u64 = 2500;
const NORMAL_START_MONEY: u64 = 750;
const HARD_START_MONEY: u64 = 250;

//true chance
const EASY_LUCKY_CHANCE: f64 = 0.75;
const NORMAL_LUCKY_CHANCE: f64 = 0.5;
const HARD_LUCKY_CHANCE: f64 = 0.25;

//true chache for text
const EASY_LUCKY_CHANCE_TEXT: u64 = 75;
const NORMAL_LUCKY_CHANCE_TEXT: u64 = 50;
const HARD_LUCKY_CHANCE_TEXT: u64 = 25;

//modifiers
const EASY_MODIFIER: &str = "easy";
const NORMAL_MODIFIER: &str = "normal";
const HARD_MODIFIER: &str = "hard";

//tax
const HARD_TAX: f64 = 0.7;
const HARD_TAX_PERCENT: &str = "30%";

//border checks
const CHECK_BORDER_MIN: f64 = 0.0;
const CHECK_BORDER_MAX: f64 = 100.0;

//double/lose points
const DOUBLE: &str = "double";
const LOSE_HALF: &str = "lose_half";
const LOSE_ZERO: &str = "lose_zero";

fn main() {
    println!("{}", "Welcome to duble my money game!".style(SYS_COLOR));   
    println!("{}", "Made by @ProtasMV".style(BG_COLOR));
    println!();
    
    loop {        
        println!("{} {} {}", "╔══╣".style(BG_COLOR), "Menu".style(SYS_COLOR),"╠═════════════╗".style(BG_COLOR));
        println!("{}", "1)Play, 2)Rules, 3)Exit".style(SYS_COLOR));
        println!("{}", "╚═══════════════════════╝".style(BG_COLOR));
        
        print!("{}", "Mode: ".style(SYS_COLOR));
        if flush().is_err() {press_to_exit()}
        
        let Ok(mode_choise) = input() else {press_to_exit(); break};
        match mode_choise.to_lowercase().trim() {
            "1"|"play"|"one" => difficult_choise(),
            "2"|"rules"|"two" => {rules(); continue},
            "3"|"exit"|"three" => {exit()}
            _ => {
                println!("{}", "invalid input, please try again".style(WRONG_COLOR));
                println!("");
                continue;
            }
        }
        println!();
    }
}

fn difficult_choise() {
    println!();
    println!("{} {} {}", "╔══╣".style(BG_COLOR), "Choise difficult".style(SYS_COLOR), "╠════════════════════════════════════════════════════════════╗".style(BG_COLOR));
    println!("{}", format!("1)Easy: start money: {EASY_START_MONEY}, risk of bad luck: {EASY_LUCKY_CHANCE_TEXT}%").style(SYS_COLOR));
    println!("{}", "difficulty modifier: If you're unlucky your money will be split into two".style(SYS_COLOR));
    println!("");
    println!("{}", format!("2)Normal: start money: {NORMAL_START_MONEY}, risk of bad luck: {NORMAL_LUCKY_CHANCE_TEXT}%").style(SYS_COLOR));
    println!("{}", format!("difficulty modifier: Just normal difficulty; it is missing").style(SYS_COLOR));
    println!("");
    println!("{}", format!("3)Hard: start money: {HARD_START_MONEY}, risk of bad luck: {HARD_LUCKY_CHANCE_TEXT}%").style(SYS_COLOR));
    println!("{}", "difficulty modifier: If you win, you will be deducted 30% of your balance in taxes".style(SYS_COLOR));
    println!("");
    println!("{}", format!("4)Custom: In this mode, you choose the settings yourself").style(SYS_COLOR));
    println!("{}", format!("difficulty modifier: You can also choose from preset difficulty modifiers").style(SYS_COLOR));
    println!("{}", "╚══════════════════════════════════════════════════════════════════════════════════╝".style(BG_COLOR));
        
    loop {
        print!("{}", "Mode: ".style(BG_COLOR));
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
            _ => {println!("{}", "invalid input, please try again".style(WRONG_COLOR)); println!(); continue;}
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
            println!("{}", format!("Money: {money}").style(SYS_COLOR));
            print!("{}", "Risk or safe? ".style(SYS_COLOR)); 
            if flush().is_err() {press_to_exit()}
            let Ok(user_risk) = input() else {press_to_exit(); break};

            match user_risk.to_lowercase().trim() {
                "1"|"risk"|"one" => {
                    let mut rng = rand::rng();
                    let lucky = rng.random_bool(lucky_chance);
                    
                    if lucky {double(&mut money)} else {nothing(&mut money, modifier)};
                    println!();
                    if money <= 0 {break} 
                },
                "2"|"safe"|"two" => {safe(money, modifier); break},
                _ => {println!("{}", "invalid input, please try again".style(WRONG_COLOR)); println!(); continue;}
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
    println!("{}", format!("Earned: {money}").style(CORRECT_COLOR));
    
    if modifier == HARD_MODIFIER {
        println!("{}", format!("Taxes: {money} - {HARD_TAX_PERCENT}").style(WRONG_COLOR));
        println!("{}", format!("Net profit: {net_money}").style(CORRECT_COLOR));
        println!();
    }
}

fn double(money: &mut i64)  {
    println!();
    *money *= 2;

    println!("{}", message_sys(DOUBLE).style(SYS_COLOR));
    println!("{}", format!("Now, your money: {money}").style(CORRECT_COLOR));
}

fn nothing(money: &mut i64, modifier: &str) {
    println!();
    *money = lose_money(*money, modifier);

    //message to user
    let message = match modifier {
        EASY_MODIFIER => message_sys(LOSE_HALF),
        _ => message_sys(LOSE_ZERO)
    };

    println!("{}", format!("{message}").style(SYS_COLOR));
    println!("{}", format!("Now, your money: {money}").style(WRONG_COLOR));
}

fn lose_money(mut money: i64, modifier: &str) -> i64 {
    money = if modifier == EASY_MODIFIER {money / 2} else {0};
    money
}

fn custom() -> (u64,  f64, String) {
    println!();
    println!("{}", "Customization parameters".style(SYS_COLOR));

    let start_money = loop {
        print!("{}", "Start money: ".style(SYS_COLOR));
        if flush().is_err() {press_to_exit()};
        
        let Ok(start_money) = input() else {press_to_exit(); continue};
        let Ok(start_money) = string_to_u64(start_money) else {continue};

        if start_money < 1 {
            if flush().is_err() {press_to_exit(); continue};
            print!("{}", "The balance cannot be less than 0".style(WRONG_COLOR));
            continue
        }

        break start_money
    };

    let chance_succes = loop {
        print!("{}", "Chance of success: ".style(SYS_COLOR));
        if flush().is_err() {press_to_exit()};
        
        let Ok(chance_success) = input() else {press_to_exit(); continue};
        let chance_success = chance_success.trim();
        let Ok(chance_success) = string_to_f64(chance_success) else {continue};
        
        if check_border(chance_success).is_err() {continue}
        let chance_success = chance_parse(chance_success);
        
        break chance_success
    };

    let modifier: String = loop {
        println!();
        
        println!("{} {} {}", "╔══╣".style(BG_COLOR), "Select modifier".style(SYS_COLOR), "╠═══════════════════════════════════════════╗".style(BG_COLOR));
        println!("{}", "1)If you're unlucky your money will be split into two".style(SYS_COLOR));        
        println!("{}", "2)Just normal difficulty, it is missing".style(SYS_COLOR));
        println!("{}", "3)If you win, you will be deducted 30% of your balance in taxes".style(SYS_COLOR));
        println!("{}", "╚════════════════════════════════════════════════════════════════╝".style(BG_COLOR));

        print!("{}", "Modifier: ".style(BG_COLOR));
        if flush().is_err() {press_to_exit()}
        
        let Ok(modifier) = input() else {press_to_exit(); continue};
        let modifier = match modifier.trim() {
            "1"|"one" => EASY_MODIFIER,
            "2"|"two" => NORMAL_MODIFIER,
            "3"|"three" => HARD_MODIFIER,
            _ => {println!("{}", "invalid input, please try again".style(WRONG_COLOR)); continue}
        };
        let Ok(modifier) = str_to_string(modifier) else {press_to_exit(); continue};
        
        break modifier
    };

    (start_money, chance_succes, modifier)
}

fn check_border(data: f64) -> Result<(), ()> {
    if data > CHECK_BORDER_MAX {
        println!("{}", "The chance of success cannot exceed 100".style(WRONG_COLOR));
        Err(())
    } else if data < CHECK_BORDER_MIN {
        println!("{}", "The chance of success cannot be less than 0".style(WRONG_COLOR));
        Err(())
    } else {
        Ok(())
    }
}

fn user_restart() -> bool {
    loop {
        println!("{}", "Do you want to restart?".style(SYS_COLOR));
        print!("{}", "1)Yes, 2)Menu: ".style(BG_COLOR));
        if flush().is_err() {press_to_exit()}

        let Ok(user_continue) = input() else {press_to_exit(); continue};
        match user_continue.to_lowercase().trim() {
            "1"|"yes"|"one" => {return true},
            "2"|"no"|"two"|"menu" => {return false},
            _ => {println!("{}", "invalid input, please try again".style(WRONG_COLOR)); continue}            
        }
    }
}

fn chance_parse(data: f64) -> f64 {
    data / 100.0
}

fn string_to_f64(data: &str) -> Result<f64, ()> {
    let data: Result<f64, ()> = match data.parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("{}", format!("Something went wrong: {er}").style(WRONG_COLOR)); Err(())}
    };
    data
}

fn str_to_string(data: &str) -> Result<String, ()> {
    let data: Result<String, ()> = match data.parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("{}", format!("Something went wrong: {er}").style(WRONG_COLOR)); Err(())}
    };
    data
}

fn string_to_u64(data: String) -> Result<u64, ()> {
    let data: Result<u64, ()> = match data.trim().parse() {
        Ok(data) => Ok(data),
        Err(er) => {println!("{}", format!("Something went wrong: {er}").style(WRONG_COLOR)); Err(())},
    };
    data
}

fn rules() {
    println!();
    println!("{} {} {}", "╔══╣".style(BG_COLOR), "Rules".style(SYS_COLOR), "╠═══════════════════════════════════════════════════════════════════════════════════╗".style(BG_COLOR));
    println!("{}", "The rules of the game are simple: you deposit an initial amount,                 
you can take a risk, and you have a 50% chance of doubling your winnings or losing everything. 
Trust your intuition, good luck!".style(SYS_COLOR));
    println!("{}", "╚══════════════════════════════════════════════════════════════════════════════════════════════╝".style(BG_COLOR));

    press_to_continue();
}

fn input() -> Result<String, ()> {
    let mut data = String::new();
    match io::stdin().read_line(&mut data) {
        Ok(_) => Ok(data),
        Err(er) => {println!("{}", format!("Something went wrong: {er}").style(WRONG_COLOR)); Err(())}
    }
}

fn flush() -> Result<(), ()> {
    match io::stdout().flush() {
        Ok(_) => Ok(()),
        Err(er) => {println!("{}", format!("Something went wrong: {er}").style(WRONG_COLOR)); Err(())}
    }
}

fn press_to_exit() {
    println!("{}", "Press any key to exit".style(SYS_COLOR));
    let _ = input();
    exit();
}

fn press_to_continue() {
    println!();
    println!("{}", "Press to continue".style(BG_COLOR));

    let _ = input();
}

fn exit() {
    std::process::exit(0)
}

fn message_sys(action: &str) -> &str {
    let mut rng = rand::rng();
    let message: Result<[&str; 5], ()> = match action {
        DOUBLE => Ok([
                "Good news! I double your money",
                "You're in luck, I'll double your money",
                "This time, luck is on your side",
                "Okey, I'll double your money",
                "Wonderful, your money doubles"
            ]),
        LOSE_HALF => Ok([
                "You lost half of your money",
                "Bad luck, your balance just dropped by half",
                "Not your day! Half of your cash is gone",
                "Rough turn, you're leaving with half of it",
                "The odds weren't with you, your money halved"
            ]),
        LOSE_ZERO => Ok([
                "You lost everything!",
                "Unfortunate, your balance is down to zero",
                "You're completely broke now",
                "Better luck next time, you lost it all",
                "Wiped out, There is nothing left"
            ]),
        _ => Err(())
    };
    
    let r_message = message.expect("Something went wrong: message choise error");
    return r_message
        .choose(&mut rng)
        .expect("Something went wrong: message rand error");
}