pub mod answers;
pub mod matrix;

pub mod utils {
    pub fn permutations(sequence: &[i32]) -> Vec<Vec<i32>> {
        if sequence.is_empty() {
            let x: Vec<Vec<i32>> = vec![vec![]];
            return x
        }

        let mut result: Vec<Vec<i32>> = Vec::new();

        let (last, rest) = sequence.split_last().unwrap();
        for (i, item) in permutations(rest).iter().enumerate() {
            let mut n = (0..item.len() + 1).collect::<Vec<usize>>();
            if i % 2 == 0 {
                n.reverse();
            }

            for k in n {
                let mut items = Vec::new();

                items.extend(&item[..k]);
                items.push(*last);
                items.extend(&item[k..]);

                result.push(items);
            }
        }

        result
    }
}
