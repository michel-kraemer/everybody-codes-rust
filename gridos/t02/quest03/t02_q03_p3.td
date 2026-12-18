var W: "" @ A; # writer
var S: "_" @ D; # stack

var A: "X_" @ B;
var B: "X_" @ B;

# mark tree top
up W;
put W 'X';

# move W to write position
up W;

# clear row above stack so we can find the last row when moving B back down
up S;
clear S;

# move S to stack position
down S;
clear S;

# count horizontally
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

      # if we see a '<' character and the stack is non-empty, print as many '@'
      # characters as there are elements on the stack
      "<@" => {
        while S == "@" {
          left S;
        }
        right S;

        while S == "@" {
          print W "@";
          right S;
        }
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

# count vertically
while B == "<" | ">" {
  while B == "<" | ">" {
    match BS {
      # push to the stack whenever we see a '<' character
      "<_" => {
        put S '@';
      }
      "<@" => {
        right S;
        put S '@';
      }

      # if we see a '>' character and the stack is non-empty, print as many '@'
      # characters as there are elements on the stack
      ">@" => {
        while S == "@" {
          left S;
        }
        right S;

        while S == "@" {
          print W "@";
          right S;
        }
        left S;
      }

      # if there is a '>' character but the stack is empty, do nothing
      ">_" => {}
    }
    up B;
  }

  # Move back B and clear stack at the same time. If the stack is non-empty,
  # this will move it one step to the left, but that's OK.
  down B;
  loop {
    match BS {
      "<@" | ">@" => {
        clear S;
        left S;
        down B;
      }
      "<_" | ">_" => {
        down B;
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

  # move to the beginning of the next column
  up B;
  right B;
}
