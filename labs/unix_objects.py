from itertools import product

def cache(trace, capacity):
    order, hits, victims = [], [], []
    for block in trace:
        hit = block in order
        if hit:
            order.remove(block)
        elif len(order) == capacity:
            victims.append(order.pop(0))
        order.append(block)
        hits.append(hit)
    return hits, victims

def cache_oracle(trace, capacity):
    hits, victims = [], []
    for i, block in enumerate(trace):
        latest = {v: when for when, v in enumerate(trace[:i])}
        retained = sorted(latest, key=latest.get, reverse=True)[:capacity]
        hit = block in retained
        if not hit and len(retained) == capacity:
            victims.append(retained[-1])
        hits.append(hit)
    return hits, victims

class ToyFile:
    def __init__(self, contents):
        self.contents = contents
        self.descriptors = {}
        self.positions = []

    def open(self, descriptor):
        self.descriptors[descriptor] = len(self.positions)
        self.positions.append(0)

    def dup(self, source, destination):
        self.descriptors[destination] = self.descriptors[source]

    def close(self, descriptor):
        del self.descriptors[descriptor]

    def read_one(self, descriptor):
        description = self.descriptors[descriptor]
        at = self.positions[description]
        if at == len(self.contents):
            return "-"
        self.positions[description] += 1
        return self.contents[at]

def check():
    count = 0
    for n in range(7):
        for items in product(range(3), repeat=n):
            for c in (1, 2, 3):
                assert cache(items, c) == cache_oracle(items, c)
                count += 1
    return count

if __name__ == "__main__":
    hits, victims = cache([0, 1, 0, 2], 2)
    assert hits == [False,False,True,False] and victims == [1]
    book = ToyFile("abc")
    book.open(0)
    book.open(2)
    book.dup(0, 1)
    a = book.read_one(0)
    book.close(0)
    output = a + book.read_one(1) + book.read_one(2)
    assert output == "aba"
    assert book.read_one(1) == "c" and book.read_one(1) == "-"
    print("lru_hits=" + "".join(str(int(x)) for x in hits))
    print(f"lru_victim={victims[0]}")
    print("descriptor_reads=" + output)
    print(f"exhaustive_cache_cases={check()}")
