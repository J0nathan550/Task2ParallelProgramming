use crate::{fibonacci::fibonacci_test, image_blur::image_blur_test, matrix::matrix_test};

mod fibonacci;
mod image_blur;
mod matrix;

fn main() {
    fibonacci_test(); 
    image_blur_test();
    matrix_test();
}