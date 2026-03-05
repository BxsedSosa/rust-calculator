use std::io;

fn clear_console() {
    print!("\x1B[2J")
}

fn sleep(secs: u64) {
    std::thread::sleep(std::time::Duration::from_secs(secs));
}

fn display_result(operation: &str, nums: [i64; 2], result: i64) {
    println!("{} {} {} = {}", nums[0], operation, nums[1], result);
    sleep(5);
}

fn display_float_result(operation: &str, nums: [f64; 2], result: f64) {
    println!("{} {} {} = {}", nums[0], operation, nums[1], result);
    sleep(5);
}

fn add(nums: [i64; 2]) {
    let result = nums[0] + nums[1];
    display_result("+", nums, result);
}

fn sub(nums: [i64; 2]) {
    let result = nums[0] - nums[1];
    display_result("-", nums, result);
}

fn mult(nums: [i64; 2]) {
    let result = nums[0] * nums[1];
    display_result("*", nums, result);
}

fn div(nums: [f64; 2]) {
    let result = nums[0] / nums[1];
    display_float_result("/", nums, result);
}

fn start_up() {
    clear_console();
    println!("Welcome to Calculator");
    sleep(3);
}

fn get_whole_number(position: &str) -> i64 {
    loop {
        let mut user_input = String::new();
        println!("Enter in {position} number:");

        io::stdin()
            .read_line(&mut user_input)
            .expect("Didn't read line!");

        match user_input.trim().parse::<i64>() {
            Ok(num) => return num,
            Err(_) => continue,
        }
    }
}

fn get_float_number(position: &str) -> f64 {
    loop {
        let mut user_input = String::new();
        println!("Enter in {position} number:");

        io::stdin()
            .read_line(&mut user_input)
            .expect("Didn't read line!");

        match user_input.trim().parse::<f64>() {
            Ok(num) => return num,
            Err(_) => continue,
        };
    }
}

fn get_whole_numbers() -> [i64; 2] {
    let first_number = get_whole_number("first");
    let second_number = get_whole_number("second");

    [first_number, second_number]
}

fn get_float_numbers() -> [f64; 2] {
    let first_number = get_float_number("first");
    let second_number = get_float_number("second");

    [first_number, second_number]
}

fn get_user_decision() -> String {
    let mut user_input = String::new();

    clear_console();
    println!("Please enter a option:\n1. Add\n2. Subtract\n3. Multiply\n4. Division\n5. Exit\n");

    io::stdin()
        .read_line(&mut user_input)
        .expect("Did not read line");

    user_input.trim().to_string().to_lowercase()
}

fn app_loop() {
    loop {
        let user_input = get_user_decision();

        match user_input.as_str() {
            "1" | "add" => add(get_whole_numbers()),
            "2" | "sub" | "subtract" => sub(get_whole_numbers()),
            "3" | "mult" | "multiply" => mult(get_whole_numbers()),
            "4" | "div" | "division" => div(get_float_numbers()),
            "exit" | "5" => break,
            _ => {
                clear_console();
                println!(
                    "You entered \" {} \"\nThis is not a valid option!",
                    user_input
                );
                sleep(2);
                continue;
            }
        };
    }
}

fn main() {
    start_up();
    app_loop();
}
