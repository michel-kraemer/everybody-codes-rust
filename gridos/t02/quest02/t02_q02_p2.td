var A: ".|#";
var B: "" @ B;
var C: "" @ C;
var D: "" @ D;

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

      "_" => {
        # We've reached the end of the grid. Go into next (AB) or previous row
        # (DC) and move the heads inwards one step
        down AB;
        up DC;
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
