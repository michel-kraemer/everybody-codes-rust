# Tapeduck

Tapeduck is a scripting language that compiles to instructions for [GridOS](https://everybody.codes/gridos/missions).

**This project is still work in progress.**

**Please note, even though the compiler has an optimization stage, the generated code will never be able to compete with handwritten solutions. This is not the goal of this project. Instead, I developed this language out of curiosity and to be able to solve the GridOS quests more easily (i.e. without having to worry too much about how to name a state).**

## Example

The following script generates GridOS instructions to solve the second part of the [tutorial](https://everybody.codes/gridos/tutorial):

```
var A: "QUACK";

loop {
  # convert characters to lowercase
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
- [License](#license)

## Getting started

Create a new file `hello.txt` with the following contents:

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

By default, the compiler runs in debug mode and does not optimize the output for number of states or lines.

Use the `-O` parameter to specify the level of optimizations:

```shell
tdc hello.txt -O2
```

Currently, there are two levels:

`-O1`: Basic optimizations:

- Merge states as much as possible
- Remove duplicate states
- Rename/shorten states

`-O2` Advanced optimizations:

- All optimizations from level 1
- Remove debug comments

## Language guide

### Defining variables

In a GridOS program, the first statement is always `HEADS`, which defines the read/write positions on the infinite grid. Similarly, in Tapeduck, you need to specify the variables you want to manipulate.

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

The following condition compares the grid cell under the variable A's head with the character "#":

```
A == "#"
```

You may use the `|` operator to compare the variable to multiple characters:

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

#### If statements

TODO if

#### Matching

TODO match

#### Loops

TODO loops, break, continue

#### While loops

TODO while

## License

Tapeduck is released under the **MIT license**. See the [LICENSE](LICENSE) file for more information.
