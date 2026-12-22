var A: "#_";
var B: "";
var C: "";

down BC;
put B '#';
right AB;

# first dig (moving right)
loop {
  match A {
    "=" => {
      put A '~';
      right ABC;
      while A == "=" {
        put A '~';
        put B '~';
        right ABC;
      }
      clear C;
    }

    "_" => {
      break;
    }
  }

  right ABC;
}

down ABC;
left AB;
right C;

# second dig (moving left)
loop {
  match A {
    "~" => {
      left ABC;
      while A == "~" {
        put B '~';
        left ABC;
      }
      clear C;
    }

    "#" => {
      clear A;
      break;
    }
  }

  left ABC;
}
