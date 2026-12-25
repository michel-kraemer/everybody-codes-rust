# DFS with separate stack

var A: "";
var L: ".#+?";
var R: ".#+?";
var T: ".#+?";
var B: ".#+?";

var S: "LRUD";

# create stack
while S == "!" {
  up S;
}

# create cursor
left L;
right R;
up T;
down B;

'outer: loop {
  # check if we found an exit
  if T == "?" {
    put T '+';
  } else if B == "?" {
    put B '+';
  } else if L == "?" {
    put L '+';
  } else if R == "?" {
    put R '+';
  }

  # try to go in all four directions
  if R == "." {
    put A '#';
    right S;
    put S 'R';
    right ALRTB;
    continue;
  }
  if L == "." {
    put A '#';
    right S;
    put S 'L';
    left ALRTB;
    continue;
  }
  if T == "." {
    put A '#';
    right S;
    put S 'U';
    up ALRTB;
    continue;
  }
  if B == "." {
    put A '#';
    right S;
    put S 'D';
    down ALRTB;
    continue;
  }

  # No direction was available. Backtrack by popping from stack.
  loop {
    match S {
      "_" => {
        # Stack is empty. We've explored everything.
        break 'outer;
      }

      "R" => {
        clear S;
        left S;
        left ALRTB;

        if L == "." {
          put A '#';
          right S;
          put S 'L';
          left ALRTB;
          break;
        }
        if T == "." {
          put A '#';
          right S;
          put S 'U';
          up ALRTB;
          break;
        }
        if B == "." {
          put A '#';
          right S;
          put S 'D';
          down ALRTB;
          break;
        }
      }

      "L" => {
        clear S;
        left S;
        right ALRTB;

        if T == "." {
          put A '#';
          right S;
          put S 'U';
          up ALRTB;
          break;
        }
        if B == "." {
          put A '#';
          right S;
          put S 'D';
          down ALRTB;
          break;
        }
      }

      "U" => {
        clear S;
        left S;
        down ALRTB;

        if B == "." {
          put A '#';
          right S;
          put S 'D';
          down ALRTB;
          break;
        }
      }

      "D" => {
        clear S;
        left S;
        up ALRTB;
      }
    }
  }
}
