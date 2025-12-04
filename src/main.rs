
pub mod position;
pub mod ply;
pub mod trans_table;
pub mod search;
pub mod bullettools;

use crate::position::Board;
use crate::bullettools::databuilder::testTopaz;

use std::env;


fn main() {

        let args: Vec<String> = env::args().collect();

        if args.len() < 3 {
            println!("to few arguments");
            return
        }

        let datain = &args[1];
        let topaz = &args[2];

        testTopaz(topaz);
}
