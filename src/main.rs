
pub mod position;
pub mod ply;
pub mod trans_table;
pub mod search;

use crate::position::Board;

use std::env;


fn main() {

        let args: Vec<String> = env::args().collect();

        if args.len() < 3 {
            println!("to few arguments");
            return
        }

}
