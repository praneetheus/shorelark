use rand::{Rng, RngCore};

#[derive(Debug)]
pub struct Network {
    layers: Vec<Layer>,
}

#[derive(Debug)]
pub struct LayerTopology {
    pub neurons: usize,
}

impl Network {
    pub fn random(rng: &mut dyn RngCore, layers: &[LayerTopology]) -> Self {
        assert!(layers.len() > 1);

        // let mut built_layers = Vec::new();

        // for i in 0..(layers.len() - 1) {
        //     let input_size = layers[i].neurons;
        //     let output_size = layers[i + 1].neurons;

        //     built_layer.push(Layer::random(
        //         input_size,
        //         output_size,
        //     ));
        // }
        
        // Self { layers: built_layers }

        let layers = layers
            .windows(2)
            .map(|layers| Layer::random(rng, layers[0].neurons, layers[1].neurons))
            .collect();
        
        Self { layers }
    }

    pub fn propagate(&self, inputs: Vec<f32>) -> Vec<f32> {
        // for layers in &self.layers {
        //     inputs = layers.propogate(inputs);
        // }
        self.layers.iter().fold(inputs, |inputs, layer| layer.propagate(inputs))
    }
}


#[derive(Debug)]
struct Layer {
    neurons: Vec<Neuron>,
}

impl Layer {
    fn propagate(&self, inputs: Vec<f32>) -> Vec<f32> {
        // let mut outputs = Vec::new();

        // for neuron in &self.neurons {
        //     let output = neuron.propagate(&inputs);
        //     outputs.push(output);
        // }

        // outputs
        self.neurons.iter().map(|neuron| neuron.propagate(&inputs)).collect()
    }

    fn random(rng: &mut dyn RngCore, input_size: usize, output_size: usize) -> Self {
        // let mut neurons = Vec::new();

        // for _ in 0..output_size {
        //     neurons.push(Neuron::random(input_size));
        // }
        let neurons = (0..output_size)
            .map(|_| Neuron::random(rng, input_size))
            .collect();

        Self { neurons }
    }
}

#[derive(Debug)]
struct Neuron {
    bias: f32,
    weights: Vec<f32>,
}

impl Neuron {
    fn propagate(&self, inputs: &[f32]) -> f32 {
        assert_eq!(inputs.len(), self.weights.len());

        // let mut output = 0.0;

        // for i in 0..inputs.len() {
        //     output += inputs[i] * self.weights[i];
        // }

        // for (&input, &weight) in inputs.iter().zip(&self.weights) {
        //     output += input * weight;
        // }

        // output += self.bias;

        let output = inputs
            .iter()
            .zip(&self.weights)
            .map(|(input, weight)| input * weight)
            .sum::<f32>();

        (self.bias + output).max(0.0)

        // output.max(0.0)
        
        // if output > 0.0 {
        //     output
        // } else {
        //     0.0
        // }
    }

    fn random(rng: &mut dyn RngCore, input_size: usize) -> Self {
        // let mut rng = rand::thread_rng();
        let bias = rng.gen_range(-1.0..=1.0);

        let weights = (0..input_size)
            .map(|_| rng.gen_range(-1.0..=1.0))
            .collect();
        
        Self { bias, weights }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn random() {
        let mut rng = ChaCha8Rng::from_seed(Default::default());
        let neuron = Neuron::random(&mut rng, 4);

        assert_relative_eq!(neuron.bias, -0.6255188);
        assert_relative_eq!(
            neuron.weights.as_slice(), 
            [0.67383957, 0.8181262, 0.26284897, 0.5238807].as_ref()
        );
    }

    #[test]
    fn propagate() {
        let neuron = Neuron {
            bias: 0.5,
            weights: vec![-0.3, 0.8],
        };

        // for testing ReLu (.max())
        assert_relative_eq!(
            neuron.propagate(&[-10.0, -10.0]),
            0.0,
        )
        
        assert_relative_eq!(
            neuron.propagate(&[0.5, 1.0]),
            (-0.3 * 0.5) + (0.8 * 0.5) + 0.5,
        )
    }

    // add tests for Layer & network
    fn layer_random() {
        todo!()
    }
    
    fn layer_propagate() {
        todo!()
    }
    
    fn network_random() {
        todo!()
    }
    
    fn network_propagate() {
        todo!()
    }

    
}