fn main() {
    let array = vec![2, 1, 5];

    println!("{:?}", add_to_array_form(&array, 806));
}

fn add_to_array_form(v: &[i32], mut k: i32) -> Vec<i32> {
    let mut result: Vec<i32> = v
        .iter()
        .rev()
        .map(|&digit| {
            let sum = digit + k;
            k = sum / 10;
            sum % 10
        })
        .collect();

    while k > 0 {
        result.push(k % 10);
        k /= 10;
    }

    result.reverse();

    result
}
