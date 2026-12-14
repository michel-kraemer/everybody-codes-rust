var A: "#=|_";
var B: "#";
var E: "_1";

right A;
up E;
up E;

loop {
  match AE {
    "|1" => {
      # found second shortest nail
      # go to first row
      loop {
        match B {
          "_" => {
            down A;
            down B;
            break;
          }
        }
        up A;
        up B;
      }
      break;
    }

    "|_" => {
      # found first shortest nail
      put E '1';
      # go to first row and next column
      loop {
        match B {
          "_" => {
            right A;
            break;
          }
        }
        up A;
        up B;
      }
    }
  }

  down A;
  down B;

  match B {
    "_" => {
      # go to first row and next column
      up A;
      up B;
      loop {
        match B {
          "_" => {
            right A;
            break;
          }
        }
        up A;
        up B;
      }
    }
  }
}

put E '_';

loop {
  match B {
    "_" => {
      break;
    }
  }

  match A {
    "=" => {
      # print nail head
      print A "|";

      # clear everything after it
      loop {
        match A {
          "!" => {
            print A "_";
          }
          "_" => {
            break;
          }
        }
      }

      # rewind to nail head
      loop {
        match A {
          "|" => {
            break;
          }
        }
        left A;
      }
    }
  }

  down A;
  down B;
}
