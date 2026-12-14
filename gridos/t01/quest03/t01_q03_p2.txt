var A: "#=~";
var B: "#~_";
var C: "#~_";
var D: "#~_";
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

# transform
loop {
  match BDC {
    "~~~" => {
      put W '~';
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

# transform
loop {
  match BDC {
    "~~~" => {
      put W '~';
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
