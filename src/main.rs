use std::{
    collections::btree_map::Range,
    fs::{self},
    process,
};

use core::array::from_fn;
fn main() {
    println!("Hello, world!");
    let str_data: String = read_input("../../inputday1.txt");
    let rotation_code = process_data(str_data);

    println!("Unlocking Code : {}", rotation_code);
}

fn read_input(path: &str) -> String {
    return fs::read_to_string(path).unwrap_or_else(|err| {
        println!("An Error Occured : {}", err);
        process::exit(1);
    });
}

fn process_data(data: String) -> u32 {
    println!("List of hund ---->");
    let list_of_hund: [u16; 100] = from_fn(|u| {
        print!("{}", u);
        u as u16
    });

    let mut unlocking_code = 0;
    let mut rotation_complete_on_num: String = String::from("");

    let mut cir_list = CircularList {
        data: list_of_hund,
        index: 50,
    };

    for rotation in data.lines() {
        let rotation_dir = rotation.chars().nth(0).unwrap_or_else(|| {
            println!("Error getting the first character of line.");
            process::exit(1);
        });

        let rotate_count: i32 = rotation[1..]
            .parse()
            .expect("Error parsing rotation count &str to integer");

        if rotation_dir == 'R' {
            print!("Right Rotation ==> [ -> {} <-", rotate_count);
            for _ in 0..rotate_count {
                rotation_complete_on_num = cir_list.next_right();

                let single_rot_on_num: u32 = rotation_complete_on_num.parse().unwrap();

                if single_rot_on_num == 0 {
                    unlocking_code += 1;
                }
            }

            println!("]");
        } else {
            print!("Left Rotation ==> [ -> {} <-", rotate_count);
            for _ in 0..rotate_count {
                rotation_complete_on_num = cir_list.next_left();
                let single_rot_on_num: u32 = rotation_complete_on_num.parse().unwrap();

                if single_rot_on_num == 0 {
                    unlocking_code += 1;
                }
            }
            println!("]");
        }

        println!("unlocking code -> {}", unlocking_code);
        //let rot_code_num: u32 = rotation_complete_on_num
        //  .parse()
        //   .expect("Error converting Rotation Complete index to int");

        // if rot_code_num == 0 {
        //     println!("rotation landed on : {}", rot_code_num);
        //unlocking_code += 1;

        //    println!("unlocking code -> {}", unlocking_code);
        //}
    }
    return unlocking_code;
}

struct CircularList {
    data: [u16; 100],
    index: usize,
}

impl CircularList {
    fn next_right(&mut self) -> String {
        if self.index == self.data.len() - 1 {
            self.index = 0;
        } else {
            self.index += 1;
        }

        print!("{} ,", self.data[self.index].to_string());
        self.data[self.index].to_string()
    }

    fn next_left(&mut self) -> String {
        if self.index == 0 {
            self.index = self.data.len() - 1;
        } else {
            self.index -= 1;
        }

        print!("{} ,", self.data[self.index].to_string());
        self.data[self.index].to_string()
    }
}

