enum Codes { Missing = 404 }

class Numbers
{
    private const int Limit = 40;
    private static readonly int[] Ready = new[] { 41, 42 };
    private int field = 43;
    public int Property { get; set; } = 44;

    [Obsolete(Reason = 45)]
    void Run(int x = 46)
    {
        var a = 3;
        var b = -4;
        const int c = 5 * 60;
        var d = x + 1 - 1 + 0 + 0x00 + 1L + 1.0;
        var e = -1;
        Call(timeout: 6);
        var f = x * 5; // flag
        var g = x > 2; // flag
        var h = new int[6]; // flag
        Call(12, x); // flag
        if (x > 7.5) { } // flag
        switch (x) { case 20: break; } // flag
        var i = new[] { 22 }; // flag
        x <<= 26; // flag
    }

    public override int GetHashCode() => 31 * 17;
    int Return() { return 28; } // flag
    int Arrow => 29; // flag
}
