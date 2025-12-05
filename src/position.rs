
use std::cmp;

use crate::ply::Ply;

const RESERVES: [usize; 6] = [0, 1, 0, 1, 2, 3];
const PIECE_CHAR: [char; 6] = [' ', ' ', 'S', 'S', 'C', 'C'];
const DELTA: [isize; 4] = [-8, -1, 8, 1];

const FLAT_COUNT: [u8; 9] = [0, 0, 0, 10, 15, 21, 30, 40, 50];
const CAP_COUNT: [u8; 9] = [0, 0, 0, 0, 0, 1, 1, 2, 2];



const FIELD_MASKS: [u64; 9] = [0, 0, 0,
    0x0007_0707,            // 3s
    0x0F0F_0F0F,            // 4s
    0x001F_1F1F_1F1F,       // 5s
    0x3F3F_3F3F_3F3F,       // 6s
    0x007F_7F7F_7F7F_7F7F,  // 7s
    0xFFFF_FFFF_FFFF_FFFF   // 8s TODO bitshifting will overflow the edges on 8s like this
];

const EDGE_MASKS: [[u64; 4]; 9] = [[0;4], [0;4], [0;4],
    [0x0000_0007, 0x0001_0101, 0x0007_0000, 0x0004_0404],
    [0x0000_000F, 0x0101_0101, 0x0F00_0000, 0x0808_0808],
    [0x0000_0000_001F, 0x0001_0101_0101, 0x001F_0000_0000, 0x0010_1010_1010],
    [0x0000_0000_003F, 0x0101_0101_0101, 0x3F00_0000_0000, 0x2020_2020_2020],
    [0x0000_0000_0000_007F, 0x0001_0101_0101_0101, 0x007F_0000_0000_0000, 0x0040_4040_4040_4040],
    [0x0000_0000_0000_00FF, 0x0101_0101_0101_0101, 0xFF00_0000_0000_0000, 0x8080_8080_8080_8080]
];

#[derive(PartialEq)]
pub enum State {
    ONGOING,
    DRAW,
    ROAD_WHITE,
    ROAD_BLACK,
    FLATS_WHITE,
    FLATS_BLACK
}



#[derive(Copy, Clone, PartialEq)]
struct BitBoard(u64);


#[derive(Copy, Clone, PartialEq)]
struct Stack(u64);


struct Game {
    halfkomi: u8,

    board: Board
}

#[derive(Copy, Clone)]
pub struct Board {
    size: u8,
    stacks: [Stack; 64],
    pieces: [u8; 64],
    heights: [u8; 64],
    bitboards: [BitBoard; 7],

    reserves: [u8; 4],
    ply: u8,
}


impl BitBoard {
    fn shift(&mut self, direction: u8) {
        match direction {
            0 => {self.0 >>= 8;}
            1 => {self.0 >>= 1;}
            2 => {self.0 <<= 8;}
            3 => {self.0 <<= 1;}
            _ => panic!("SHIFTING BITBOARD WITH INVALID DIRECTION")
        }
    }

    fn toggle(&mut self, idx: usize) {
        self.0 ^= 1 << idx;
    }

    fn set(&mut self, idx: usize) {
        self.0 |= 1 << idx;
    }

    fn flood(&mut self) {
        self.0 |= (self.0 >> 8) | (self.0 >> 1) | (self.0 << 8) | (self.0 << 1);
    }
}


impl Stack {
    fn take(&mut self, count: u8) -> u64 {
        let top = self.0 & ((1 << count) - 1);
        self.0 >>= count;
        top
    }

    fn put(&mut self, pile: u64, count: u16) {
        self.0 = (self.0 << count) | pile;
    }

    fn color(&self) -> u64 {
        self.0 & 1
    }
}


impl Board {
    fn empty(size: u8) -> Board {
        Board {
            size: size,
            stacks: [Stack(0); 64],
            pieces: [6; 64],
            heights: [0; 64],
            bitboards: [BitBoard(0), BitBoard(0), BitBoard(0), BitBoard(0), BitBoard(0), BitBoard(0), BitBoard(FIELD_MASKS[size as usize])],

            reserves: [0; 4],
            ply: 0
        }
    }

    pub fn doply(&mut self, ply: Ply) {
        let mut idx = ply.idx();
    

        if ply.is_placement() { 
            let piece = ply.piece();

            // PLACEMENT
            self.stacks[idx] = Stack((piece & 1) as u64);
            self.heights[idx] = 1;
            self.bitboards[6].toggle(idx);
            self.bitboards[piece as usize].set(idx);
            self.pieces[idx] = piece;

            self.reserves[RESERVES[piece as usize]] -= 1;

        } else {
            // SPREAD
            let dir = DELTA[ply.direction() as usize];
            let (c, drops) = ply.drops();
            let mut count = self.size - c as u8;

            let mut hand = self.stacks[idx].take(count);
            self.heights[idx] -= count;
            
            let toppiece = self.pieces[idx];

            for drop in drops {
                self.bitboards[self.pieces[idx] as usize].toggle(idx);
                self.pieces[idx] = if self.heights[idx] == 0 {6} else {self.stacks[idx].color() as u8};
                self.bitboards[self.pieces[idx] as usize].set(idx);

                // idx = (idx as isize + dir) as usize;
                idx = if dir > 0 {idx + dir as usize} else {idx - (-dir) as usize}; //TODO what the hell was i cooking here??????
                count -= drop as u8;
                self.stacks[idx].put(hand >> count, drop);
                self.heights[idx] += drop as u8;
                hand &= (1 << count) - 1;

            }
            self.bitboards[self.pieces[idx] as usize].toggle(idx);
            self.pieces[idx] = toppiece;
            self.bitboards[toppiece as usize].set(idx);
        }
        self.ply += 1
        // TODO check winconditions? | eval? | hashing?
    }

    pub fn get_tps(&self) -> String {
        let mut tps = String::new();

        for x in 0..self.size {
            let mut empty = 0;
            for y in 0..self.size {
                let idx = ((self.size-1-x) * 8 + (y)) as usize;

                if self.heights[idx] == 0 {
                    empty += 1;
                } else {
                    if empty > 0 {
                        tps.push('x');
                        if empty > 1 {
                            tps.push_str(&format!("{}", empty));
                        }
                        tps.push(',')
                    }
                    empty = 0;
                    for i in (0..self.heights[idx]).rev() {
                        tps.push(if (self.stacks[idx].0 >> i) & 1 == 0 {'1'} else {'2'});
                    }
                    if self.pieces[idx] > 1 {
                        tps.push(PIECE_CHAR[self.pieces[idx] as usize]);
                    }
                    if y < self.size-1 {
                        tps.push(',');
                    }
                }
            }
            if empty > 0 {
                tps.push('x');
            }
            if empty > 1 {
                tps.push_str(&format!("{}", empty));
            }
            if x != self.size-1 {
                tps.push('/');
            }
        }
        tps.push_str(&format!(" {} {}", (self.ply & 1) + 1, self.ply / 2 + 1));
        tps
    }

    pub fn from_tps(tps: &String) -> Board {
        let v: Vec<&str> = tps.split_whitespace().collect();

        let rows: Vec<&str> = v[0].split("/").collect(); //collecting only to turn it back into an iter feels ridiculous, but oh well
        let size: usize = rows.len();

        let mut board = Board::empty(size as u8);

        board.ply = v[2].parse::<u8>().unwrap() * 2 + v[1].parse::<u8>().unwrap() - 3;
        board.reserves = [FLAT_COUNT[size], FLAT_COUNT[size], CAP_COUNT[size], CAP_COUNT[size]];

        for (y, row) in rows.into_iter().enumerate() {
            let mut x: usize = 0;
            for stack in row.split(",") {
                if stack.starts_with("x") {
                    x += if stack.len() == 1 {1} else {stack[1..].parse::<u8>().unwrap() as usize};
                } else {
                    let idx: usize = (size - 1 - y) * 8 + x;
                    let mut piece: u8 = 0;

                    board.bitboards[6].toggle(idx);
                    if stack.ends_with("C") {
                        board.heights[idx] = stack.len() as u8 - 1;
                        for (i, c) in stack[..stack.len()-1].chars().rev().enumerate() {
                            if c == '2' {board.stacks[idx].0 |= 1 << i;}
                        }
                        piece = 4 + board.stacks[idx].color() as u8;
                        board.reserves[board.stacks[idx].color() as usize] += 1;
                        board.reserves[2 + board.stacks[idx].color() as usize] -= 1;

                    } else if stack.ends_with("S") {
                        board.heights[idx] = stack.len() as u8 - 1;
                        for (i, c) in stack[..stack.len()-1].chars().rev().enumerate() {
                            if c == '2' {board.stacks[idx].0 |= 1 << i;}
                        }
                        piece = 2 + board.stacks[idx].color() as u8;

                    } else {
                        board.heights[idx] = stack.len() as u8;
                        for (i, c) in stack.chars().rev().enumerate() {
                            if c == '2' {board.stacks[idx].0 |= 1 << i;}
                        }
                        piece = board.stacks[idx].color() as u8;
                    }

                    board.bitboards[piece as usize].set(idx);
                    board.pieces[idx] = piece;

                    for i in 0..board.heights[idx] {
                        board.reserves[((board.stacks[idx].0 >> i) & 1) as usize] -= 1;
                    }
                    
                    x += 1;
                }
            }
        }
        board
    }

    pub fn gen_moves(&self) -> Vec<Ply> {

        let mut moves = vec![];

        // TODO swap opening

        let color = self.ply & 1;
        
        for x in 0..self.size as usize {
            for y in 0..self.size as usize {
                let idx = x*8 + y;

                if self.heights[idx] == 0 {
                    if self.reserves[color as usize] > 0 {
                        moves.push(Ply::placement(idx, color));
                        moves.push(Ply::placement(idx, 2 + color));
                    }
                    if self.reserves[2+color as usize] > 0 {
                        moves.push(Ply::placement(idx, 4 + color));
                    }
                } else if self.stacks[idx].color() == color as u64 {
                    let count = cmp::min(self.heights[idx], self.size);
                    let delta = 1 << (self.size - count);

                    for direction in 0u8..4 {
                        let range = self.spread_limits(idx, direction);
                        let m = idx as u32 | ((direction as u32) << 6);

                        if range & 1 == 1 && self.pieces[idx] >= 4 {
                            // Smash logic
                            if range >= 2 {
                                self.gen_spreads(&mut moves, delta, delta, range >> 1, 1 << (self.size - 1), m); //todo mark smashes?
                            }
                            self.gen_spreads(&mut moves, 1 << (self.size-1), delta, (range >> 1) + 1, 1 << self.size, m); 
                        } else if range >= 2 {
                            self.gen_spreads(&mut moves, delta, delta, range >> 1, 1 << self.size, m);
                        }
                    }
                }
            }
        }

        moves
    }

    fn gen_spreads(&self, moves: &mut Vec<Ply>, mut pattern: u32, delta: u32, range: u32, limit: u32, progress: u32) {
        while pattern < limit {
            moves.push(Ply(progress | ((1 << self.size) | pattern) << 8));

            pattern += if pattern.count_ones() == range {
                pattern & pattern.wrapping_neg()
            } else { delta };
        }
    }

    fn spread_limits(&self, idx: usize, dir: u8) -> u32 {
        let mut bb = BitBoard(1 << idx);
        for limit in 0..self.size as u32 {
            bb.shift(dir);
            bb.0 &= FIELD_MASKS[self.size as usize];
            bb.0 &= !(self.bitboards[4].0 | self.bitboards[5].0);
            if bb.0 == 0 {
                return limit << 1;
            }

            bb.0 &= !(self.bitboards[2].0 | self.bitboards[3].0);
            if bb.0 == 0 {
                return (limit << 1) | 1; 
            }
        }

        0 //should be unreachable
    }

    pub fn game_state(&self) -> State {
        if self.has_road(1 - (self.ply & 1) as usize) {
            State::ROAD_WHITE //TODO return correct colors
        } else if self.has_road((self.ply & 1) as usize) {
            State::ROAD_BLACK
        } else if self.pieces[6] == 0 {
            //BOARD FILL
            State::DRAW
        } else if self.reserves[0] == 0 && self.reserves[2] == 0 {
            State::DRAW //WHITE OUT OF RESERVES
        } else if self.reserves[1] == 0 && self.reserves[3] == 0 {
            State::DRAW //BLACK OUT OF RESERVES
        } else {
            State::ONGOING
        }

    }

    fn has_road(&self, color: usize) -> bool {
        let pieces = self.bitboards[color].0 | self.bitboards[4 + color].0;

        for start in 0..2 {
            let mut connections = BitBoard(pieces & EDGE_MASKS[self.size as usize][start]);
            let mut prev = BitBoard(0);

            while prev != connections {
                prev = connections;
                connections.flood();
                connections.0 &= pieces & FIELD_MASKS[self.size as usize];
                if connections.0 & EDGE_MASKS[self.size as usize][2 + start] != 0 {return true;}
            }
        }
        false
    }

}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tps_load_create(){
        let tps = String::from("2,x,2,111S,2,12/2,122S,2122,1S,x,1/x,111,1,11S,x2/21122112C,x,212S,2S,2,1212S/1,112S,21221S,2S,x2/21,222,x,12S,x2 2 30");
        let result = Board::from_tps(&tps).get_tps();
        assert_eq!(result, tps);
    }

    #[test]
    fn tps_load() {
        let tps = String::from("2,x,2,111S,2,12/2,122S,2122,1S,x,1/x,111,1,11S,x2/21122112C,x,212S,2S,2,1212S/1,112S,21221S,2S,x2/21,222,x,12S,x2 2 30");
        let board = Board::from_tps(&tps);

        assert_eq!(board.stacks[16].0, 0b10011001);
        assert_eq!(board.pieces[16], 5);
        assert_eq!(board.heights[16], 8);
        
        assert_eq!(board.stacks[10].0, 0b10110);
        assert_eq!(board.pieces[10], 2);
        assert_eq!(board.heights[10], 5);
        
        assert_eq!(board.reserves[0], 2);
        assert_eq!(board.reserves[1], 1);
        assert_eq!(board.reserves[2], 1);
        assert_eq!(board.reserves[3], 0);

        assert_eq!(board.bitboards[0].0, 0x0020_0600_0101);
        assert_eq!(board.bitboards[1].0, 0x3505_0010_0002);
        assert_eq!(board.bitboards[2].0, 0x0808_0800_0400);
        assert_eq!(board.bitboards[3].0, 0x0002_002C_0A08);
        assert_eq!(board.bitboards[4].0, 0x0000_0000_0000);
        assert_eq!(board.bitboards[5].0, 0x0000_0001_0000);
    }

    #[test]
    fn road_test(){
        let board = Board::from_tps(&String::from("2,1211C,x,21,1,1/12,212,1S,2S,2,12S/11221212C,x,21,1,2,1/2,2,2,1,12S,1/2,2,2,2,2,12S/2,2,2,2,1,1 1 41"));
        assert_eq!(board.has_road(1), true);
        assert_eq!(board.has_road(0), false);
    }
}