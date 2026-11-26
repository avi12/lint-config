using System;
using System.Runtime.InteropServices;

record Wide(int A, int B, int C, int D, int E); // flag
delegate void Many(int a, int b, int c, int d, int e); // flag
class Primary(int a, int b, int c, int d, int e) { } // flag
class Shapes : Base
{
    public Shapes(int a, int b, int c, int d, int e) { } // flag
    public Shapes(int a, int b, int c, int d) { }
    public void Five(int a, int b, int c, int d, int e) { } // flag
    public virtual void Open(int a, int b, int c, int d, int e) { } // flag
    public void Rest(int a, int b, int c, int d, params int[] e) { } // flag
    public void Short(int a, int b, int c, params int[] d) { }
    public override void Over(int a, int b, int c, int d, int e) { }
    [DllImport("x.dll")] public static extern void Outer(int a, int b, int c, int d, int e);
    public int this[int a, int b, int c, int d, int e] => a; // flag
    public void Inner()
    {
        Func<int, int, int, int, int, int> make = (int a, int b, int c, int d, int e) => a; // flag
        void Local(int a, int b, int c, int d, int e) { } // flag
    }
}
