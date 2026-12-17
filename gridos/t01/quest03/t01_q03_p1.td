var A: "#=~";
var B: "#~_";
var C: "#~";
var W: "";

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
  match BAC {
    "~~~" => {
      put W '~';
    }

    "**_" => {
      break;
    }
  }

  right A;
  right B;
  right C;
  right W;
}
