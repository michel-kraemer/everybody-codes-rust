# gridosc

Compiles/transpiles a high-level script language to instructions for [GridOS](https://everybody.codes/gridos/missions).

**The compiler/transpiler is still work in progress. It generates very verbose instructions. Optimizations are planned.** 

**Please note, even though there might be some optimizations in future versions, the generated code will never be able to compete with handwritten solutions. This is not the goal of this project. Instead, I developed this transpiler (a) out of curiosity, (b) to solve the GridOS problems in a high-level language, and (c) to be able to solve them at all.**

## Example

The following script generates GridOS instructions to solve the [tutorial](https://everybody.codes/gridos/tutorial):

```
var A: "QUACK";

loop {
  match A {
    "Q" => {
      write A "q";
    }
    "U" => {
      write A "u";
    }
    "A" => {
      write A "a";
    }
    "C" => {
      write A "c";
    }
    "K" => {
      write A "k";
    }
    "_" => {
      break;
    }
  }
}
```
