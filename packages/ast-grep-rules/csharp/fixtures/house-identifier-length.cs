class Names {
  int Run(int x, int by, int id) { // flag
    var ab = 3; // flag
    var i = 0;
    var total = x + by + id + ab + i;
    return total;
  }

  int Go() { // flag
    return 1;
  }

  protected override void OnKeyDown(object e) {
    var ab = e; // flag
  }
}
