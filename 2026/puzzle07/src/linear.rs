use num::{ Complex, BigRational, Zero };

pub fn echelon_form(matrix : &mut Vec<Vec<Complex<BigRational>>>) -> (Vec<usize>, Vec<usize>)
{
    let equations = matrix.len();
    let variables = matrix[0].len()-1;

    let mut row = 0;
    let mut pivots = Vec::new();
    let mut free   = Vec::new();
    for col in 0 .. variables
    {
        match (row .. equations).find(|&i| !matrix[i][col].is_zero())
        {
            None    => free.push(col),
            Some(i) =>
            {
                pivots.push(col);
                matrix.swap(row, i);

                let (above, below) = matrix.split_at_mut(row+1);
                let pivot_row = &mut above[row];
                let pivot_val = pivot_row[col].clone();
                for below_row in below.iter_mut()
                {
                    let below_val = below_row[col].clone();
                    if below_val.is_zero() { continue }

                    for (a, b) in pivot_row[col ..].iter().zip(below_row[col ..].iter_mut())
                    {
                        *b = pivot_val.clone() * b.clone() - below_val.clone() * a.clone();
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

    while matrix.last().map(|r| r.iter().all(|k| k.is_zero())).unwrap_or(false)
    {
        matrix.pop();
    }

    (pivots, free)
}

pub fn back_substitute(matrix : &[Vec<Complex<BigRational>>], pivots : &[usize], vars : &mut [Complex<BigRational>])
{
    for (row, &pivot) in matrix.iter().zip(pivots.iter()).rev()
    {
        let (sum, coeffs) = row.split_last().unwrap();
        let mut sum = sum.clone();
        for (c, v) in coeffs[pivot+1 ..].iter().zip(vars[pivot+1 ..].iter())
        {
            sum -= c * v;
        }
        vars[pivot] = sum / row[pivot].clone();
    }
}
