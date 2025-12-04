


use crate::position::Board;
use crate::position::State;


fn perft(depth: usize, pos: Board) -> Vec<usize> {
    if pos.game_state() != State::ONGOING {
        let mut ret = vec![0; depth+1];
        ret[0] = 1;
        return ret;
    } 

    if depth == 1 {
        return vec![1, pos.gen_moves().len()];
    }

    let moves = pos.gen_moves();
    //get moves

    let mut ret = vec![0; depth + 1];
    ret[0] = 1;

    for m in moves {
        // println!("{m}");
        let mut next = pos.clone();
        next.doply(m);
        for (i, v) in perft(depth - 1, next).into_iter().enumerate() {
            ret[i+1] += v;
        }
    }

    ret
}


#[cfg(test)]
mod tests {
    use super::*;

    fn test_perft(tps: &str, expect: Vec<usize>){
        let pos = Board::from_tps(&String::from(tps));

        let result = perft(expect.len() - 1, pos);
        assert_eq!(expect, result);
    }
    #[test]
    fn test_6_1(){
        test_perft("x,2,2,22S,2,111S/21S,22C,112,x,1112S,11S/x,2,112212,2,2S,2/x,2,121122,x,1112,211/21C,x,1,2S,21S,x/2S,x,212,1S,12S,1S 1 33", 
            vec![1, 56, 17322, 1419637, 280504959])
    }
}