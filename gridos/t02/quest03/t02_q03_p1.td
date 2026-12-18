var W: "" @ A; # writer
var S: "" @ D; # stack

var A: "X_" @ B;

# mark tree top
up W;
put W 'X';

# move W to write position
up W;

# move S to stack position
down S;

while A == "<" | ">" {
  while A == "<" | ">" {
    match AS {
      # push to the stack whenever we see a '>' character
      ">_" => {
        put S '@';
      }
      ">@" => {
        right S;
        put S '@';
      }

      # if we see a '<' character and the stack is non-empty, print '@' and pop
      # from it
      "<@" => {
        print W "@";
        clear S;
        left S;
      }

      # if there is a '<' character but the stack is empty, do nothing
      "<_" => {}
    }
    right A;
  }

  # Move back A and clear stack at the same time. If the stack is non-empty,
  # this will move it one step to the left, but that's OK.
  left A;
  loop {
    match AS {
      "<@" | ">@" => {
        clear S;
        left AS;
      }
      "<_" | ">_" => {
        left A;
      }
      "_@" => {
        clear S;
        left S;
      }
      "__" => {
        break;
      }
    }
  }

  # move to the beginning of the next row
  up A;
  while A == "_" {
    right A;
  }
}
