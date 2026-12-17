var A: "#=|_";

right A;

loop {
  match A {
    "|" => {
      # go to first row
      loop {
        match A {
          "_" => {
            down A;
            break;
          }
        }
        up A;
      }
      break;
    }
    "_" => {
      # go to first row
      up A;
      loop {
        match A {
          "_" => {
            right A;
            break;
          }
        }
        up A;
      }
    }
  }
  down A;
}

loop {
  print A "|";
  loop {
    match A {
      "_" => {
        break;
      }
    }
    print A "_";
  }

  loop {
    match A {
      "|" => {
        break;
      }
    }
    left A;
  }
  down A;

  match A {
    "_" => {
      break;
    }
  }
}
