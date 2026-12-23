# Tapeduck

Tapeduck is a scripting language that compiles to instructions for [GridOS](https://everybody.codes/gridos/missions).

It has a **nicer and more readable syntax** than pure GridOS code. Tapeduck provides **higher-level constructs** such as `if`, `loop`, `match`, and `while` statements (see the [example](#example) below). Also, **there are no states!**

In general, Tapeduck makes it slightly easier to solve GridOS quests, but there are a few caveats:

- **Tapeduck it is no silver bullet!** It does not magically solve the puzzle for you nor does it generate the most optimized code anyone could ever come up with. You still have to do the thinking yourself: you have to find an approach, plan ahead, and decide which steps to take to pass all test cases and to get a reasonable score. The higher-level constructs provided by Tapeduck just relieve you from the burden of implementing them in pure GridOS over and over again. The code is also a bit more readable and perhaps easier to reason about, but that's about it.

- Also, even though the compiler has an optional optimization stage, **the generated code will never be able to compete with handwritten solutions** (in fact the non-optimized code is extremely verbose and slow). This is not and has never been the goal of the project. Instead, I developed Tapeduck out of curiosity (I love compiler construction!) and to be able to solve the GridOS quests quicker and in a more readable language.

- **The project is in a very early stage.** Expect bugs, and expect things to break or fail. PRs (non-AI-based) are welcome of course! See the [contributing](#contributing) section below.

## Example

The following Tapeduck script generates GridOS instructions to solve the sample quest from the [tutorial](https://everybody.codes/gridos/tutorial):

```
var A: "QUACK";

loop {
  # convert characters to lowercase
  loop {
    match A {
      "Q" => { print A "q"; }
      "U" => { print A "u"; }
      "A" => { print A "a"; }
      "C" => { print A "c"; }
      "K" => { print A "k"; }
      "_" => { break; }
    }
  }

  # skip to the next line
  down A;
  left A;

  # stop if the next line is empty
  if A == "_" {
    break;
  }

  # rewind to the beginning of the line
  while A == "!" {
    left A;
  }
  right A;
}

```

## Table of contents

- [Getting started](#getting-started)
- [Language guide](#language-guide)
  - [Defining variables](#defining-variables)
  - [Moving heads](#moving-heads)
  - [Printing](#printing)
  - [Comments](#comments)
  - [Control flow](#control-flow)
    - [Conditions](#conditions)
    - [If statements](#if-statements)
    - [Matching](#matching)
    - [Loops](#loops)
    - [While loops](#while-loops)
    - [Labels](#labels)
- [Why the name "Tapeduck"?](#why-the-name-tapeduck)
- [License](#license)

## Getting started

First download a binary for your platform from the [releases page](https://github.com/michel-kraemer/everybody-codes-rust/releases) or build the compiler yourself with `cargo build --release`.

Then, create a new file `hello.txt` with the following contents:

```
var W: "";

print W "Hello_world";
```

Compile the program to GridOS instructions:

```shell
tdc hello.txt
```

Copy the compiler's output into GridPad and run it. It should print `Hello world` at head `A`.

### Optimized output

By default, the compiler runs in debug mode and does not optimize the output for number of states or lines. However, you can enable the optimization mode, which tries to merge states and to avoid unnecessary work.

Use the `-O` parameter to specify the level of optimization:

```shell
tdc hello.txt -O2
```

Currently, there are three levels:

`-O1`: Basic optimizations:

- Merge states as much as possible without breaking the program
- Remove no-op states
- Remove duplicate states
- Rename/shorten states

`-O2` Advanced optimizations:

- All optimizations from level 1
- Remove unused variables
- Remove debug comments

`-O3` Aggressive optimizations:

- All optimizations from level 2
- Assume that no two heads in the program ever write to the same cell at the
  same time. This allows for more aggressive state merging as write operations
  can be reordered. ATTENTION: If two heads actually write to the same cell at
  the same time, this optimization may break the program!

## Language guide

### Defining variables

In a GridOS program, the first statement is always `HEADS`. It defines the read/write positions on the infinite grid. Similarly, in Tapeduck, you need to specify the variables you want to manipulate.

The following example defines a new variable `A`:

```
var A: "";
```

Variable names must consist of exactly one uppercase ASCII letter (A-Z).

The string after the variable name represents the variable's alphabet, i.e. all characters the read position may ever see. This is used to transparently generate 'else' branches in [`conditions`](#conditions) of [`match`](#matching), [`if`](#if-statements), and [`while`](#while-loops) statements.

The following example defines a variable `B` with the possible characters `Q`, `U`, `A`, `C`, and `K`:

```
var B: "QUACK";
```

By default, all variables start at head position `A`. If you want to position a variable at another head at the beginning of the program, you can use the `@` operator:

```
var B: "QUACK" @ D;
```

You may even position multiple variables at the same head:

```
var A: "" @ D;
var B: "QUACK" @ D;
```

> Note: Make sure to specify the whole alphabet of all variables, especially during development of your program (you may remove symbols later when you refine it). The optional optimizer very aggressively prunes everything that is unused or not referenced, and if you fail to follow this advice, you may end up with a blank GridOS program.

### Moving heads

Use the following statements to move a variable's head left, right, up, or down:

```
left A;
right A;
up B;
down C;
```

You may move multiple heads into the same direction with just one instruction:

```
down ABC;
```

### Printing

The `put` statement writes a single character into a variable (i.e into the grid cell under the variable's head):

```
put A 'C';
```

Note that the character must be enclosed in single quotes.

If you want to write a string (multiple characters at once), you can use the `print` statement:

```
print "Hello";
```

The statement automatically advances the variable's head to the right one step after each character.

Note that strings must be enclosed in double quotes.

You can clear the grid cell under the variable's head as follows:

```
clear A;
```

Alternatively, put a space character into the variable:

```
put A '_';
```

> Note: Just like in GridOS, the space character is represented by an underline `_`.

### Comments

Use the `#` character to place a comment:

```
# This is a comment
```

Everything after the `#` character until the end of the line will be treated as a comment.

Comments can also be placed at the end of lines containing instructions:

```
put A '@';  # put '@' into the grid cell under variable A's head
```

### Control flow

Control flow statements allow you to run instructions based on some condition.

#### Conditions

Since GridOS is very limited in terms of what can be matched, Tapeduck only supports equal-to conditions.

The following condition compares the grid cell under variable A's head with the character `#`:

```
A == "#"
```

You may use the `|` operator to compare the variable to multiple characters (logical OR):

```
A == "#" | "-" | "*"
```

You may also compare two variables simultaneously:

```
AB == "#-"
```

This condition matches if (and only if) `A` equals `#` and `B` equals `-`. There must be exactly as many characters on the right side of the comparison operator `==` as there are variables on the left. Otherwise, this is a syntax error.

You may even compare multiple variables to multiple patterns as follows:

```
ACB == "#.-" | "#++"
```

This condition matches if `A` equals the `#` character and `C` and `B` equal `.` and `-` or `+` and `+`, respectively.

> Note: Similarly to GridOS, you may use the `!` character to match a non-empty value, the `*` character to match any value, as well as `_` to match blank cells.

#### If statements

An if statement allows you to conditionally run instructions based on the contents of one or more variables.

The following condition moves variable A's head to the right if the cell under it contains an `@` character:

```
if A == "@" {
  right A;
}
```

You may use arbitrary conditions with multiple variables and patterns (see [conditions](#conditions) above):

```
if AB == ".." | "##" {
  down AB;
}
```

If statements support arbitrary combinations of `else if` and `else` branches:

```
if A == "@" {
  right A;
} else if B == "@" {
  right B;
} else {
  left AB;
}
```

#### Matching

A match statement allows you to conditionally run instructions based on the contents of one or more variables. In contrast to simple [if statements](#if-statements), `match` allows you to specify multiple conditions and corresponding instructions.

The following statement either moves variable A's head to the right if the cell under it already contains an `@` character or it writes this character into the cell (and then moves to the right, see [printing](#printing)).

```
match A {
  "@" => {
    right A;
  }

  "_" => {
    print A "@";
  }
}
```

Similar to if statements, `match` allows multiple variables with arbitrary patterns. Just like described in the section on [conditions](#conditions), the number of characters in each pattern must match the number of variables. Otherwise, this is a syntax error. Also, the `|` operator can be used to match against multiple patterns at the same time:

```
match AB {
  "@_" | "#_" => {
    clear A;
    right A;
  }

  "__" => {
    right A;
  }
}
```

This statement clears the cell under A's head and moves it to the right if it contains an `@` or `#` character and B is blank, or it just moves to the right if the both cells are empty.

#### Loops

Use the `loop` statement to repeat instructions indefinitely:

```
loop {
  right A;

  # ... more instructions
}
```

You can use the `break` keyword to literally break out of a loop which would otherwise run indefinitely. `break` is typically used together with [if](#if-statements) or [match](#matching) statements:

```
loop {
  if A == "_" {
    break;
  }
  right A;
}
```

The `continue` statement allows you to jump back to the beginning of a loop and to skip any instruction that would follow:

```
loop {
  match A {
    "@" => {
      print A "P";
      continue;
    }

    "_" => {
      break;
    }
  }

  clear A;
  right A;
}
```

> Note: `break` and `continue` always refer to the innermost loop. You can use [labels](#labels) to change this behavior.

> Note: In optimization mode, loops that don't contain a `break` statement will be removed entirely from the output as they are dangling (i.e. there is no path to the GridOS `STOP` state).

#### While loops

A while loop works just like a normal [loop](#loops) but with a [condition](#conditions) that decides when to exit the loop or if the loop should be executed at all.

The following snippet is a typical pattern to rewind variable A's head to the beginning of a sequence of `#` characters:

```
while A == "#" {
  left A;
}
right A;  # move back to the first '#' character
```

You can use `break` and `continue` statements in while loops too. See the section on [loops](#loops) for more information.

You may also use [labels](#labels) to break or continue a labelled while loop.

#### Labels

`loop` and `while` statements can be labelled so you can `break` or `continue` a specific loop as follows:

```
'my_label: loop {
  while A == "_" {
    up A;
    if A == "P" {
      break 'my_label;
    }
  }
  right A;
}
```

## Why the name "Tapeduck"?

GridOS simulates a Turing machine and a Turing machine has an infinitely sized tape. A *tape deck* (*e* instead of *u*) is a device to play back magnetic tapes (I still remember the old times when I used to play music cassettes on my stereo). Everybody Codes' logo is a *duck* and ducks often appear in the puzzle stories or in Easter eggs.

## Contributing

Pull requests are more than welcome! I accept bug fixes, new features, documentation improvements, etc. Any help is appreciated!

**Please note that this repository has a strict non-AI policy** (see main [README](../../README.md) for more information). Any pull request generated with AI will be rejected.

## License

Tapeduck is released under the **MIT license**. See the [LICENSE](../../LICENSE) file for more information.
