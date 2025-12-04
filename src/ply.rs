
use std::fmt;



// 0x0003F  idx
// 0x000C0  spread dir
// 0x1FF00  drops pattern
// 0x20000  smash flag
// 0x001C0  placement piece

#[derive(Copy, Clone)]
pub struct Ply(pub u32);

impl Ply {
    pub fn is_placement(&self) -> bool { self.0 < 1 << 9 }

    pub fn idx(&self) -> usize {(self.0 & 0x3F) as usize}

    pub fn direction(&self) -> u8 {((self.0 >> 6) & 0x3) as u8}

    pub fn drops(&self) -> (u16, Drops) { 
        let mut d = Drops((self.0 >> 8) as u16 & 0x1FF);
        (d.next().unwrap(), d)
    }

    pub fn is_smash(&self) -> bool {(self.0 >> 17) == 1}

    pub fn piece(&self) -> u8 {(self.0 >> 6) as u8}


    pub fn null() -> Self {
        Ply(0)
    }

    pub fn placement(idx: usize, piece: u8) -> Self {
        Ply(idx as u32 | (piece as u32) << 6)
    }

    pub fn spread(idx: usize, direction: u8, drops: u32) -> Self {
        Ply(idx as u32 | ((direction as u32) << 6) | (drops << 8))
    }

    pub fn smash(idx: usize, direction: u8, drops: u32) -> Self {
        Ply(idx as u32 | ((direction as u32) << 6) | (drops << 8) | (1 << 17))
    }

    // TODO
    pub fn from_ptn(ptn: String) {
        
    }

}



impl fmt::Display for Ply {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

        let sq = format!("{}{}", (b'a' + (self.0 & 7) as u8) as char, ((self.0 >> 3) & 7) + 1);

        if self.is_placement() {
            // placement
            let piece = self.piece();

            if piece > 3 {
                write!(f, "C");
            } else if piece > 1 {
                write!(f, "S");
            }
            write!(f, "{sq}")
            

        } else {
            // spread
            
            let (c, drops) = self.drops();

            let count = 6 - c; //todo make size agnostic

            if count > 1 {
                write!(f, "{count}");
            }

            write!(f, "{sq}{}", match self.direction() {
                0 => "-",
                1 => "<",
                2 => "+",
                3 => ">",
                _ => ""
            });

            for i in drops {
                write!(f, "{i}");
            }
            // if drops.count() > 1 {
            //     write!(f, "{drops}");
            // }

            fmt::Result::Ok(())            
        }
    }

}

pub struct Drops(u16);

impl Iterator for Drops {
    type Item = u16;

    fn next(&mut self) -> Option<Self::Item> {
        (self.0 != 0).then(|| {
            let r = self.0.trailing_zeros();
            self.0 = (self.0 >> r) ^ 1;
            r as u16
        })
    }
}