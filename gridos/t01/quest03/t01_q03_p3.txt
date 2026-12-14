var A: "#=~";
var B: "#~_";
var C: "#~_";
var D: "#~_";
var E: "1_";
var W: "";

up E;

loop {
  match A {
    "#" => {
      right A;
    }

    "=" => {
      print A "~";
    }

    "_" => {
      left A;
      loop {
        match A {
          "!" => {
            left A;
          }

          "_" => {
            break;
          }
        }
      }
      right A;
      break;
    }
  }
}

left B;
right C;
down W;

loop {
  # transform
  loop {
    match BDC {
      "~~~" => {
        put W '~';
        put E '1';
      }
    }
    match A {
      "_" => {
        break;
      }
    }

    right A;
    right B;
    right C;
    right D;
    right W;
  }

  match E {
    "_" => {
      break;
    }
  }
  put E '_';

  # move all heads to left
  left A;
  left B;
  left C;
  left D;
  left W;
  loop {
    match A {
      "!" => {
        left A;
        left B;
        left C;
        left D;
        left W;
      }
      "_" => {
        right A;
        right B;
        right C;
        right D;
        right W;
        break;
      }
    }
  }

  down B;
  down C;
  down D;
  down W;
}
