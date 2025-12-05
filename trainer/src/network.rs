




fn loss(output: i32, target: i32) {    
    output - target
} 


impl etaknybot::NNUE6 {


    fn backprop(&self, target: i32) {

        dL_dW = loss(output, target) * input;
        dL_dB = loss(output, target);

    }

    fn update(&self) {
        weights = weights - dL_dW * rate;
        bias = bias - dL_dB * rate;
    }

}

impl etaknybot::Accumulator_6 {

    fn backprop(&self, delta: [i32; HIDDEN_SIZE_6]) {

        //crelu
        //if value == 0 or max val (QA = 255) delta = 0, else delta
    
        //dL_dW = delta.t().dot(input)
        //this is essentially:
        //for Wi->o the delta at o * input i

        //dL_dB = delta

    }

    fn update(&self) {

        //weight I O -= deltaO * inputI * rate
        //bias -= delta

    }

}