# Problema 55
# Convertir un numero en base 10 a otra base menor que 10

n = int(input("Numero Base 10: "))
b = int(input("Convertir a base: "))
i = 0
r = 0

# primero saco los residuos (quedan al reves)
while n > 0:
    d = n % b
    n //= b
    i = i * 10 + d

# y aqui los volteo
while i > 0:
    d = i % 10
    i //= 10
    r = r * 10 + d

print()
print("Resultado:", r)
