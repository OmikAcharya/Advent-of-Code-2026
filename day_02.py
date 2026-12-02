path = input()

counts = dict()
rotation = "roygbv"

for ch in path:
    if ch in counts:
        counts[ch]+=1
    else:
        counts[ch] = 1

path = ""
pos = 0
for i in range(len(rotation)):
    ch = rotation[i]
    if ch in counts:
        pos = i
        path += (ch * counts[ch])
        break

for i in range(len(rotation)-1, pos, -1):
    ch = rotation[i]
    if ch in counts:
        path += (ch * counts[ch])
        
res = 0 
curr = 0
for mv in path:
    tmp = 1
    curr = (curr + 1) % 6
    while rotation[curr] != mv:
        curr += 1
        curr %= 6
        tmp += 1

    res += tmp

print(res)