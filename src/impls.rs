use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::{Ident, spanned::Spanned};

pub fn stringify_with_line_num(name: Ident, input: TokenStream) -> syn::Result<TokenStream> {
    let end_line = input.span().unwrap().end().line();
    let padding_num = end_line.to_string().chars().count().max(4); // `xxxx| ` の `xxxx` 部分の幅

    let mut current_line = input.span().unwrap().line();
    let mut res = format!("{current_line: >padding_num$}| "); // 最初の行数表示
    let mut current_col = 1;

    // Spanそれ自体を取りまわすと
    // Groupのdelimiter周りで意図通りにいかない
    // そのため柔軟に情報を指定可能な構造体を利用
    #[derive(Debug)]
    struct TokenInfo {
        str: String,
        line: usize,
        start_col: usize,
        end_col: usize,
    }

    // トークンツリーがグループの場合に容易に呼び出せるよう、
    // 文字列への結果の挿入はクロージャとして切り出す
    let mut add_tt = |token: TokenInfo| {
        // dbg!(&token); // extra-traits featureを有効にしておくとデバッグ可能

        // 行が変わったら改行と行番号を追加
        if current_line < token.line {
            for i in (current_line + 1)..=token.line {
                // パディングしてくれる書き方
                res.push_str(&format!("\n{i: >padding_num$}| "));
            }
            // 行・列を更新
            current_line = token.line;
            current_col = 1;
        }

        // 先頭のインデント等が適切になるよう間隙に空白を追加
        res.push_str(
            " ".repeat(token.start_col.saturating_sub(current_col))
                .as_str(),
        );
        res.push_str(&token.str);

        // 列を更新
        current_col = token.end_col;
    };

    fn rec(input: TokenStream, add_tt: &mut impl FnMut(TokenInfo)) {
        for tt in input {
            match tt {
                TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {
                    let span = tt.span().unwrap();
                    let token = TokenInfo {
                        str: tt.to_string(),
                        line: span.start().line(),
                        start_col: span.start().column(),
                        end_col: span.end().column(),
                    };

                    add_tt(token);
                }
                TokenTree::Group(group) => {
                    // グループの場合
                    // - かっこの始め
                    // - 再帰処理
                    // - かっこの終わり
                    // の順で追加処理を行う

                    let span = group.span().unwrap();
                    let open_token = TokenInfo {
                        str: delim_start(group.delimiter()).to_string(),
                        line: span.start().line(),
                        start_col: span.start().column(),
                        end_col: span.start().column() + 1,
                    };
                    add_tt(open_token);

                    rec(group.stream(), add_tt);

                    let close_token = TokenInfo {
                        str: delim_end(group.delimiter()).to_string(),
                        line: span.end().line(),
                        start_col: span.end().column() - 1,
                        end_col: span.end().column(),
                    };
                    add_tt(close_token);
                }
            }
        }
    }

    rec(input.clone(), &mut add_tt);

    Ok(quote::quote! {
        const #name: &str = #res;

        #input
    })
}

/// かっこの始め
fn delim_start(d: Delimiter) -> &'static str {
    match d {
        Delimiter::Parenthesis => "(",
        Delimiter::Brace => "{",
        Delimiter::Bracket => "[",
        Delimiter::None => "",
    }
}

/// かっこの終わり
fn delim_end(d: Delimiter) -> &'static str {
    match d {
        Delimiter::Parenthesis => ")",
        Delimiter::Brace => "}",
        Delimiter::Bracket => "]",
        Delimiter::None => "",
    }
}
