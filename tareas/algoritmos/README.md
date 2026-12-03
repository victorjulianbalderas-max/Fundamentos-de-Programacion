# Algoritmos - Fundamentos de programación

Los 102 problemas resueltos del libro *Fundamentos de programación C++ - Más de 100 algoritmos codificados*,
pasados a Java, C#, Python, Rust y PSeInt.

Cada problema tiene el mismo número en todos los lenguajes (p001 = Problema 1, p002 = Problema 2, ...).

## Carpetas

| Carpeta    | Qué tiene |
|------------|-----------|
| `python/`  | `p001_suma.py` ... `p102_procedimiento_burbuja.py` |
| `java/`    | `P001Suma.java` ... `P102ProcedimientoBurbuja.java` |
| `csharp/`  | `P001Suma.cs` ... `P102ProcedimientoBurbuja.cs` |
| `rust/`    | `p001_suma.rs` ... `p102_procedimiento_burbuja.rs` |
| `pseint/`  | `p001_suma.psc` ... `p102_procedimiento_burbuja.psc` |
| `corridas/`| la salida de cada programa con datos de prueba, una carpeta por lenguaje |

## Temas

- 1 al 10: estructura secuencial
- 11 al 25: selectiva simple y doble
- 26 al 40: selectiva múltiple
- 41 al 55: repetitiva "mientras"
- 56 al 70: repetitiva "para"
- 71 al 85: arreglos (vectores y matrices)
- 86 al 95: cadenas de caracteres
- 96 al 102: subalgoritmos (funciones y procedimientos)

## Cómo correrlos

Python:

    python python/p001_suma.py

Java (desde Java 11 se puede correr el .java directo):

    java java/P001Suma.java

C# (cada archivo es una clase con su Main; en Visual Studio se pega en un proyecto de consola,
o con .NET 10):

    dotnet run csharp/P001Suma.cs

Rust:

    rustc rust/p001_suma.rs -o p001.exe
    p001.exe

PSeInt: abrir el .psc con PSeInt y darle Ejecutar (F9).

## Notas

- En PSeInt los arreglos empiezan en 1 (en los demás lenguajes en 0), por eso ahí las posiciones
  salen +1. PSeInt tampoco tiene `break`, entonces donde el libro sale del ciclo uso `Mientras` con una bandera.
- El 24 (ecuación de segundo grado) lo dejé con `(2 * a)` entre paréntesis, porque en el libro
  viene `/ 2 * a` y así da mal las raíces cuando `a` no es 1.
- El 37 (dados): en el libro la condición de PLATA tiene un `&&` que debería ser `||`; ya está corregido.
- El 33: el libro dice "CIENCIAS" en el código pero en la tabla es Administración, puse ADMINISTRACION.
- El 59: en el libro el for empieza en 1 de 5 en 5 y cuenta de más; lo puse a empezar en 5.
