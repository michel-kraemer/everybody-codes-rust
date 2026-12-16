var A: ".|#";
var B: "" @ B;

loop {
  # look for center column
  while A == "." | "#" {
    right A;
    left B;
  }

  # move A and B outwards and copy # characters
  loop {
    left A;
    right B;

    match A {
      "#" => {
        put B '#';
      }

      "_" => {
        # We've reached the end of the grid. Go into next row and move A and B
        # inwards one step
        down AB;
        right A;
        left B;
        break;
      }
    }
  }

  # check if we've processed all rows
  if A == "_" {
    break;
  }
}
