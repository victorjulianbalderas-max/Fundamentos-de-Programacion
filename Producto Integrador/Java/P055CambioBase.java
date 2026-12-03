// Problema 55
// Convertir un numero base 10 a otra base menor que 10.
import java.util.Scanner;

public class P055CambioBase {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, b, d, i = 0, r = 0;

        System.out.print("Numero Base 10: ");
        n = sc.nextInt();
        System.out.print("Convertir a base: ");
        b = sc.nextInt();

        while (n > 0) {
            d = n % b;
            n /= b;
            i = i * 10 + d;
        }
        // los residuos quedaron al reves, hay que voltearlos
        while (i > 0) {
            d = i % 10;
            i /= 10;
            r = r * 10 + d;
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}
