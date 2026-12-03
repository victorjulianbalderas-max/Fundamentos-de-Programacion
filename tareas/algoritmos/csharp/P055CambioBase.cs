// Problema 55
// Base 10 a otra base menor que 10.
using System;

class P055CambioBase
{
    static void Main()
    {
        int n, b, d, i = 0, r = 0;

        Console.Write("Numero Base 10: ");
        n = int.Parse(Console.ReadLine());
        Console.Write("Convertir a base: ");
        b = int.Parse(Console.ReadLine());

        while (n > 0)
        {
            d = n % b;
            n /= b;
            i = i * 10 + d;
        }
        while (i > 0)
        {
            d = i % 10;
            i /= 10;
            r = r * 10 + d;
        }

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}
