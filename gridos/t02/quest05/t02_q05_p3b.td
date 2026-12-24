# This variant does not need a separate stack. The directions taken are written
# directly into the grid. It requires fewer steps but more rules because the
# alphabet of the LRTB heads is larger.

var A: "";
var L: ".#+RUD";
var R: ".#+LUD";
var T: ".#+LRD";
var B: ".#+LRU";

# create cursor
left L;
right R;
up T;
down B;

put A '#';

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
  if T == "." {
    up ALRTB;
    put A 'U';
    continue;
  }
  if R == "." {
    right ALRTB;
    put A 'R';
    continue;
  }
  if L == "." {
    left ALRTB;
    put A 'L';
    continue;
  }
  if B == "." {
    down ALRTB;
    put A 'D';
    continue;
  }

  # No direction was available. Backtrack.
  loop {
    match A {
      "#" => {
        # We're back at the start, so we've explored everything.
        break 'outer;
      }

      "U" => {
        put A '#';
        down ALRTB;

        if R == "." {
          right ALRTB;
          put A 'R';
          break;
        }
        if L == "." {
          left ALRTB;
          put A 'L';
          break;
        }
        if B == "." {
          down ALRTB;
          put A 'D';
          break;
        }
      }

      "R" => {
        put A '#';
        left ALRTB;

        if L == "." {
          left ALRTB;
          put A 'L';
          break;
        }
        if B == "." {
          down ALRTB;
          put A 'D';
          break;
        }
      }

      "L" => {
        put A '#';
        right ALRTB;

        if B == "." {
          down ALRTB;
          put A 'D';
          break;
        }
      }

      "D" => {
        put A '#';
        up ALRTB;
      }
    }
  }
}
