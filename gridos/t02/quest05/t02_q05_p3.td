var A: "";
var L: ".#+LRUD";
var R: ".#+LRUD";
var T: ".#+LRUD";
var B: ".#+LRUD";

var S: "LRUD";

# create stack
while S == "!" {
  up S;
}

# create cursor
down B;
up T;
left L;
right R;

loop {
  loop {
    # check if we found an exit
    loop {
      if L == "?" {
        put L '+';
        break;
      }
      if R == "?" {
        put R '+';
        break;
      }
      if T == "?" {
        put T '+';
        break;
      }
      if B == "?" {
        put B '+';
        break;
      }
      break;
    }

    # try to go in all four directions
    if L == "." {
      put A 'L';
      right S;
      put S 'L';
      left ALRTB;
      break;
    }
    if R == "." {
      put A 'R';
      right S;
      put S 'R';
      right ALRTB;
      break;
    }
    if T == "." {
      put A 'U';
      right S;
      put S 'U';
      up ALRTB;
      break;
    }
    if B == "." {
      put A 'D';
      right S;
      put S 'D';
      down ALRTB;
      break;
    }

    # No direction was available. Backtrack by popping from stack.
    loop {
      match S {
        "_" => {
          # Stack is empty. We've explored everything.
          break;
        }

        "L" => {
          clear S;
          left S;
          right ALRTB;

          if R == "." {
            put A 'R';
            right S;
            put S 'R';
            right ALRTB;
            break;
          }
          if T == "." {
            put A 'U';
            right S;
            put S 'U';
            up ALRTB;
            break;
          }
          if B == "." {
            put A 'D';
            right S;
            put S 'D';
            down ALRTB;
            break;
          }
        }

        "R" => {
          clear S;
          left S;
          left ALRTB;

          if T == "." {
            put A 'U';
            right S;
            put S 'U';
            up ALRTB;
            break;
          }
          if B == "." {
            put A 'D';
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
            put A 'D';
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
          put A '#';
        }
      }
      put A '#';
    }

    if S == "_" {
      break;
    }
  }

  if S == "_" {
    break;
  }
}