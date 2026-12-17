var A: ".|#-_";
var B: "" @ B;
var C: "" @ C;
var D: "" @ D;

var E: "+_" @ E;

loop {
  loop {
    loop {
      # look for center column
      while A == "." | "#" {
        right AD;
        left BC;
      }

      # move A and B as well as D and C outwards and copy # characters
      loop {
        left AD;
        right BC;

        match A {
          "#" => {
            put B '#';
            put C '#';
            put D '#';
          }

          "_" | "|" => {
            # We've reached the end of the tile. Go into next (AB) or previous
            # row (DC) and move the heads inwards one step
            down AB;
            up CD;
            right AD;
            left BC;
            break;
          }
        }
      }

      # check if we've processed all rows
      if A == "-" {
        break;
      }
    }

    # move AB up and CD down until the end of the tile again
    up AB;
    down CD;
    while A == "." | "#" {
      up AB;
      down CD;
    }
    down AB;
    up CD;

    # move all heads to the next tile to the right
    right EABCD;
    while E == "-" {
      right EABCD;
    }

    # check if we've already processed all tiles in this row
    if E == "_" {
      break;
    }
  }

  # move all heads to the left until we reach the left edge of the grid
  left EABCD;
  while E == "-" | "+" {
    left EABCD;
  }

  # move the heads into the grid again
  right EABCD;
  while E == "-" {
    right EABCD;
  }

  # move to the next tile to the bottom
  down EABCD;
  while E == "|" {
    down EABCD;
  }

  # check if we've processed all rows
  if E == "_" {
    break;
  }
}
