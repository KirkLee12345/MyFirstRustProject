use rand::Rng;

fn main() {
    let ans:i64 = rand::thread_rng().gen_range(1..101);
    println!("{}", "随机数字已生成...");
    let mut cnt = 0;
    loop {
        println!("请输入你猜的数字：");
        cnt += 1;
        let user_input = input(cnt);
        if user_input < ans {
            println!("笑了！");
        }
        else if user_input > ans {
            println!("打了！");
        }
        else {
            println!("你猜对了！");
            break;
        }
    }
    println!("游戏结束！");


}

fn input(cnt:i64) -> i64 {
    let a = rand::thread_rng().gen_range(1..101);
    println!("用户第 {} 次输入：{}", cnt, a);
    a
}
