var A: "=";

right A;

# find shortest nail
loop {
  match A {
    "|" => {
      # go to first row
      while A == "!" {
        up A;
      }
      down A;
      break;
    }
    "_" => {
      # go to next column
      right A;
      up A;
      while A == "!" {
        up A;
      }
    }
  }
  down A;
}

loop {
  # print nail head
  print A "|";

  # clear everything after it
  while A == "!" {
    print A "_";
  }

  # return to nail head
  while A == "_" {
    left A;
  }
  down A;

  if A == "_" {
    break;
  }
}
