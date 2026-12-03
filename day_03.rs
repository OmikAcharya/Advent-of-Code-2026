use std::fs::File;
use std::io::BufReader;
use std::io::BufRead;

fn get_lines() -> Result<Vec<String>, std::io::Error> {
    BufReader::new(&File::open("./input.txt")?)
        .lines()
        .collect()
}

fn main() {
    let res = get_lines();
    let optional_arr: Vec<String>;
    match res {
        Ok(v) => optional_arr = v,
        Err(_v) => return,
    }   
    
    let mut arr: Vec<Vec<char>> = Vec::new();
    for row in optional_arr{
        arr.push(row.chars().collect());
    }
    
    // solve_part1(arr);
    solve_part2(arr);
}

fn solve_part1(arr: Vec<Vec<char>>){
    let n = arr.len();
    let m = arr[0].len();
    let mut res = 0;
    for i in 0..n{
        for j in 0..m{
            if arr[i][j] != '#' { 
                continue;
            }
            
            for k in j+1..m{
                let travel = k - j;
                if i+travel < n && arr[i][k] == '#' && arr[i+travel][k] ==  '#' && arr[i+travel][j] ==  '#' {
                    res+=1;
                }
            }
        }
    }
    
    println!("{}", res);
}

fn solve_part2(arr: Vec<Vec<char>>){
    let n = arr.len();
    let m = arr[0].len();
    let mut res = 0;
    
    for i in 0..n{
        for j in 0..m{
            if arr[i][j] != '#' { 
                continue;
            }
            // (i, j) is top left corner
            // (k, m) is top right corner
            
            for x in i..n{
                for y in j+1..m{
                    if (x == i && y == j) || arr[x][y] != '#' {
                        continue;
                    }
                    
                    let down_d = x - i;
                    let right_d = y - j;
                    
                    if down_d > right_d {
                        let mut c:i32 = i as i32 - right_d as i32;
                        let mut d:i32 = j as i32 + down_d as i32;
                        if 0 > c || c >= n as i32 || 0 > d || d >= m as i32 || arr[c as usize][d as usize] != '#' {
                            continue;
                        }
                        c = x as i32 - right_d as i32;
                        d = y as i32 + down_d as i32;
                        if 0 > c || c >= n as i32 || 0 > d || d >= m as i32 || arr[c as usize][d as usize] != '#' {
                            continue;
                        }
                    }else{
                        let mut c:i32 = i as i32 + right_d as i32;
                        let mut d:i32 = j as i32 - down_d as i32;
                        if 0 > c || c >= n as i32 || 0 > d || d >= m as i32 || arr[c as usize][d as usize] != '#' {
                            continue;
                        }
                        c = x as i32 + right_d as i32;
                        d = y as i32 - down_d as i32;
                        if 0 > c || c >= n as i32 || 0 > d || d >= m as i32 || arr[c as usize][d as usize] != '#' {
                            continue;
                        }
                    }
                    
                    res += 1;
                }
            }
        }
    }
    
    println!("{}", res);
}
