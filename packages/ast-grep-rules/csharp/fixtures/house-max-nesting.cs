class Depth
{
    void Run(int n)
    {
        if (n > 0)
        {
            for (var i = 0; i < n; i++)
            {
                while (i < n)
                {
                    if (i == 1) { } // flag
                }
            }
        }

        if (n > 0) { } else if (n < 0) { } else if (n == 0) { if (n > 0) { if (n > 1) { } } }

        foreach (var c in "x")
        {
            switch (c)
            {
                case 'a':
                    do
                    {
                        try { } // flag
                        catch { }
                    } while (n > 0);
                    break;
            }
        }

        using (null)
        {
            lock (this)
            {
                if (n > 0) { }
            }
        }

        if (n > 0)
        {
            if (n > 1)
            {
                if (n > 0)
                {
                    Action a = () => { if (n > 0) { } }; // flag
                    void Inner() { if (n > 0) { } } // flag
                    try { } finally { } // flag
                }
                else if (n < 0) { }
            }
        }
    }
}
