# Tapeduck

Tapeduck is a scripting language that compiles to instructions for [GridOS](https://everybody.codes/gridos/missions).

**This project is still work in progress.**

**Please note, even though the compiler has an optimization stage, the generated code will never be able to compete with handwritten solutions. This is not the goal of this project. Instead, I developed this language out of curiosity and to be able to solve the GridOS quests more easily (i.e. without having to worry too much about how to name a state).**

## Examples

The following script generates GridOS instructions to solve the [tutorial](https://everybody.codes/gridos/tutorial):

```
var A: "QUACK";

loop {
  match A {
    "Q" => print A "q",
    "U" => print A "u",
    "A" => print A "a",
    "C" => print A "c",
    "K" => print A "k",
    "_" => break,
  }
}
```

It produces the following optimized instructions:

```
HEADS A
START * 0 * S
0 Q 0 q R
0 U 0 u R
0 A 0 a R
0 C 0 c R
0 K 0 k R
0 _ STOP * S
```

Tapeduck supports high-level constructs such as `if` and `while`. The second tutorial can be solved with the following program:

```
var A: "QUACK";

loop {
  loop {
    match A {
      "Q" => print A "q",
      "U" => print A "u",
      "A" => print A "a",
      "C" => print A "c",
      "K" => print A "k",
      "_" => break,
    }
  }
  down A;
  left A;
  if A == "_" {
    break;
  }
  while A == "!" {
    left A;
  }
  right A;
}
```
