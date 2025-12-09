use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::{Ident, spanned::Spanned};

pub fn stringify_with_line_num(name: Ident, input: TokenStream) -> syn::Result<TokenStream> {
    let end_line = input.span().unwrap().end().line();
    let padding_num = end_line.to_string().chars().count().max(4); // `xxxx| ` の `xxxx` 部分の幅

    let mut current_line = input.span().unwrap().line();
    let mut res = format!("{current_line: >padding_num$}| ");
    let mut current_col = 1;

    #[derive(Debug)]
    struct TokenInfo {
        str: String,
        line: usize,
        start_col: usize,
        end_col: usize,
    }

    let mut add_tt = |token: TokenInfo| {
        // dbg!(&token); // extra-traits featureを有効にしておくとデバッグ可能

        // 行が変わったら改行と行番号を追加
        if current_line < token.line {
            for i in (current_line + 1)..=token.line {
                res.push_str(&format!("\n{i: >padding_num$}| "));
            }
            current_line = token.line;
            current_col = 1;
        }

        res.push_str(
            " ".repeat(token.start_col.saturating_sub(current_col))
                .as_str(),
        );
        res.push_str(&token.str);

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

fn delim_start(d: Delimiter) -> &'static str {
    match d {
        Delimiter::Parenthesis => "(",
        Delimiter::Brace => "{",
        Delimiter::Bracket => "[",
        Delimiter::None => "",
    }
}

fn delim_end(d: Delimiter) -> &'static str {
    match d {
        Delimiter::Parenthesis => ")",
        Delimiter::Brace => "}",
        Delimiter::Bracket => "]",
        Delimiter::None => "",
    }
}
