fn gauss_jordan_elimination(matrix: &mut [[f32; 4]; 3]) {
    if matrix[0][0] == 0.0 {
        for i in 0..matrix[0].len() {
            matrix[0][i] += 1.0;
        }
    }

    for c in 0..matrix.len() {
        let row_divider = matrix[c][c];
        if row_divider != 1.0 {
            for e in 0..matrix[c].len() {
                matrix[c][e] = matrix[c][e] / row_divider;
            }
        }
        for r in 0..matrix.len() {
            let row_subtraction_multiplier = matrix[r][c];
            if r != c {
                for e in 0..matrix[r].len() {
                    matrix[r][e] -= matrix[c][e] * row_subtraction_multiplier
                }
            }
        }
    }
}

fn main() {
    let mut matrix = [
        [8.0, -8.0, -9.0, -1.0],
        [-10.0, 15.0, -9.0, -25.0],
        [-9.0, -1.0, 7.0, 3.0],
    ];

    gauss_jordan_elimination(&mut matrix);

    let last_index = matrix[0].len() - 1;
    for i in 0..matrix[0].len() {
        println!("{}", matrix[i][last_index])
    }
}

