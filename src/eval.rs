



const STACK_DEPTH_6 = 10;
const INPUT_SIZE_6 = 36 * (6 + 2 * STACK_DEPTH_6);

const HIDDEN_SIZE_6 = 1024;

const SCALE: i32 = 400;
const QA: i16 = 255;
const QB: i16 = 64;


fn crelu(x: i16) -> i32 {
    i32::from(x).clamp(0, i32::from(QA))
}


struct NNUE6 {
    feature_weights: [Accumulator; INPUT_SIZE_6],
    feature_bias: Accumulator,
    output_weights: [i16; 2 * HIDDEN_SIZE_6],
    output_bias: i16
}

impl NNUE6 {
    pub fn evaluate(&self, us: &Accumulator, them: &Accumulator) -> i32 {
        let mut output = i32::from(self.output_bias);

        for (&input, &weight) in us.vals.iter().zip(&self.output_weights[..HIDDEN_SIZE_6]) {
            output += crelu(input) * i32::from(weight);
        }

        for (&input, &weight) in them.vals.iter().zip(&self.output_weights[HIDDEN_SIZE_6..]) {
            output += crelu(input) * i32::from(weight);
        }

        output *= SCALE;

        output /= i32::from(QA) * i32::from(QB);

        output
    }
}


struct Accumulator_6 {
    values: [i16; HIDDEN_SIZE_6]
}

impl Accumulator_6 {
    pub fn new(net: &NNUE6) -> Self {
        net.feature_bias
    }

    pub fn add_feature(&mut self, idx: usize, net: &NNUE6) {
        for (i, d) in self.vals.iter_mut().zip(&net.feature_weights[idx].vals) {
            *i += *d;
        }
    }

    pub fn remove_feature(&mut self, idx: usize, net: &NNUE6) {
        for (i, d) in self.vals.iter_mut().zip(&net.feature_weights[idx].vals) {
            *i -= *d;
        }
    }

    //TODO add/remove stack?
}
