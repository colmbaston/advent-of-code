use std::num::Complex;

pub fn echelon_form(matrix : &mut Vec<Vec<Complex<f64>>>) -> (Vec<usize>, Vec<usize>)
{
    let equations = matrix.len();
    let variables = matrix[0].len()-1;

    let mut row = 0;
    let mut pivots = Vec::new();
    let mut free   = Vec::new();
    for col in 0 .. variables
    {
        match (row .. equations).find(|&i| matrix[i][col] != Complex::new(0.0, 0.0))
        {
            None    => free.push(col),
            Some(i) =>
            {
                pivots.push(col);
                matrix.swap(row, i);

                let (above, below) = matrix.split_at_mut(row+1);
                let pivot_row = &mut above[row];
                let pivot_val = pivot_row[col];
                for below_row in below.iter_mut()
                {
                    let below_val = below_row[col];
                    if below_val == Complex::new(0.0, 0.0) { continue }

                    for (a, b) in pivot_row[col ..].iter().zip(below_row[col ..].iter_mut())
                    {
                        *b = pivot_val * *b - below_val * *a;
                    }
                }

                row += 1;
                if row == equations
                {
                    free.extend(col+1 .. variables);
                    break
                }
            }
        }
    }

    while matrix.last().map(|r| r.iter().all(|&k| k == Complex::new(0.0, 0.0))).unwrap_or(false)
    {
        matrix.pop();
    }

    (pivots, free)
}

pub fn back_substitute(matrix : &[Vec<Complex<f64>>], pivots : &[usize], vars : &mut [Complex<f64>])
{
    for (row, &pivot) in matrix.iter().zip(pivots.iter()).rev()
    {
        let (&(mut sum), coeffs) = row.split_last().unwrap();
        for (&c, &v) in coeffs[pivot+1 ..].iter().zip(vars[pivot+1 ..].iter())
        {
            sum = sum - c * v;
        }
        vars[pivot] = sum / row[pivot];
    }
}
