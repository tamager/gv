use std::io::{self, Write};
use std::process::Command;

fn main() {
    loop {
        // 1. プロンプト '>' を表示（改行したくないので print! を使用）
        print!("> ");
        io::stdout().flush().expect("フラッシュ失敗");

        // 2. ユーザーの入力を読み込む
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("入力の読み込みに失敗しました");

        let cmd = input.trim(); // 改行コードなどを取り除く

        // 3. "exit" と入力されたら終了
        if cmd == "exit" || cmd == "quit" {
            break;
        }

        // 4. 何も入力されなかったら次へ
        if cmd.is_empty() {
            continue;
        }

        // 5. 入力された文字列をそのままシェルで実行
        let status = Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .status(); // .output()ではなく.status()を使うと、実行結果が直接画面に出ます

        if let Err(e) = status {
            eprintln!("コマンドの起動に失敗しました: {}", e);
        }
    }
}
