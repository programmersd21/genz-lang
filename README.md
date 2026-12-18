# genz-lang (`.bruh`)

<table>
  <tr>
    <td align="center"><img src="assets/meme1.png" width="250" alt="meme1"></td>
    <td align="center"><img src="assets/meme2.png" width="250" alt="meme2"></td>
    <td align="center"><img src="assets/meme3.png" width="250" alt="meme3"></td>
  </tr>
</table>

![blazingly fast](https://img.shields.io/badge/blazingly%20fast-no%20cap-brightgreen)
![memory safe](https://img.shields.io/badge/memory%20safe-trust%20me%20bro-blue)
![vibes](https://img.shields.io/badge/vibes-immaculate-ff69b4)

i really sat down, opened my editor, and built a programming language where `let him cook` is a variable declaration. i have zero excuses. traditional languages had 50 years to evolve and still make me write `public static void main`, so i fixed computer science instead of going outside.

## why does this exist?

c++ gave me segfaults, java gave me `abstractsingletonproxyfactorybean`, and javascript gave me `[] + {} == "[object object]"`. at 2 am i looked at my life choices, sighed, and replaced every keyword with gen-z slang in rust 2024. somehow it compiles with zero warnings, which is more than can be said for any of my other repos.

## the syntax cheat sheet

| standard | `genz-lang` | vibe |
| --- | --- | --- |
| `let x = 10` | `let him cook x = 10` | also accepts `let her cook` / `let them cook` |
| `if` / `else` | `vibe check <cond> { ... } ngl { ... }` | chain `ngl vibe check` if you're indecisive |
| `while` | `hold up <cond> { ... }` | infinite loops are your own problem |
| `fn` | `cook fib(n) { ... }` | recursion supported until i blow the stack |
| `return` | `serve <expr>` | `serve` alone returns `ghosted` |
| `print` | `yapping(<expr>)` / `yap(<expr>)` | prints to stdout |
| `true` / `false` | `no cap` / `fr` / `bussin` \| `cap` / `sus` | booleans |
| `null` | `ghosted` / `npc` | just like my texts |
| `exit(0)` | `absolute cinema` | prints `[Process exited with 0 — absolute cinema]` |
| `//` & `#!` | `// comment` & `#!/usr/bin/env genz-lang` | native linux shebang support |

## live code example (`examples/fizzbuzz.bruh`)

```bruh
#!/usr/bin/env genz-lang

// classic fizzbuzz, gen-z edition
let him cook i = 1

hold up i <= 20 {
    vibe check i % 15 == 0 {
        yapping("fizzbuzz")
    } ngl vibe check i % 3 == 0 {
        yapping("fizz")
    } ngl vibe check i % 5 == 0 {
        yapping("buzz")
    } ngl {
        yapping(i)
    }
    let him cook i = i + 1
}

absolute cinema
```

## skill issue showcase

when my code breaks (which is often), `genz-lang` doesn't sugarcoat it:

```text
Error: 💀 SKILL ISSUE: bro really tried to divide by 0
   ╭─[ crash.bruh:2:15 ]
   │
 2 │ let him cook x = 10 / 0
   │                  ──┬───
   │                    ╰───── math ain't mathing, cannot divide by 0
───╯
```

## quickstart / installation

run directly with cargo:

```bash
cargo run -- examples/fizzbuzz.bruh
cargo run -- examples/fibonacci.bruh
cargo run -- examples/brainrot.bruh
```

install the binary from source and run `.bruh` files natively on linux:

```bash
cargo install --path .
chmod +x examples/fizzbuzz.bruh
./examples/fizzbuzz.bruh
```

or grab a prebuilt binary from [github releases](../../releases) if you don't feel like compiling rust.

debug flags for when i blame the parser instead of my own code:

```bash
cargo run -- examples/fizzbuzz.bruh --tokens
cargo run -- examples/fizzbuzz.bruh --ast
```

## contributing / disclaimer

prs welcome if they compile with zero warnings. i am begging you, do not deploy this to prod unless you want to get ratio'd by your cto.
