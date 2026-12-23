"""A check run against the in-order reference: the library with its products summed in order.

    python check/inorder.py check/life_check.py 300
    INORDER_EINSUM=none python check/inorder.py check/replay.py brain 30

The library's products go through the platform's BLAS, which sums in lanes and fuses each
multiply with its add; NumPy's ``einsum`` sums in fused lanes of its own. The core sums in
order. Under this launcher the reference sums as the core does, and a check then shows what
of a gap is the order of a sum.

It works on macOS, by inserting a library. The process starts again with
``target/inorder/libinorder.dylib`` inserted (``DYLD_INSERT_LIBRARIES``), which takes the place
of the double precision dot, matrix-vector, matrix-matrix and rank-k products and the scaled
add that NumPy and SciPy import from the Accelerate framework (``check/inorder/inorder.c``
names each); then the script runs as the main module with the arguments that follow it. Build
the library once, in the crate's folder:

    mkdir -p target/inorder
    clang -O2 -ffp-contract=off -dynamiclib -o target/inorder/libinorder.dylib \\
        check/inorder/inorder.c -framework Accelerate

``numpy.einsum`` is replaced for the contractions ``INORDER_EINSUM`` names, their subscripts
apart by ``;``: each output is one sum from 0.0 over the summed indices, ascending, the
operands multiplied left to right. Unset, it names the recall memory's contractions
(``RECALL``), which the core sums in order; ``none`` names none and ``all`` every contraction
(the core mirrors NumPy's lanes for the code's gather, the hearing and one energy of the
recall memory, so ``all`` parts the two there). With ``INORDER_COUNT`` set the contractions
made and the products replaced are printed when the process ends, a ``*`` before a
contraction summed in order.
"""
import atexit
import os
import runpy
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LIBRARY = os.path.join(os.path.dirname(HERE), "target", "inorder", "libinorder.dylib")
# the recall memory's contractions: its addressing, its reads and its energy
RECALL = "bc,bmc->bm;bk,bmk->bm;bmk,bmk->bm;bm,bmc->bc;bm,bmk->bk;bm,bmw->bw;bm,bm->b"

if sys.platform != "darwin":
    sys.exit("check/inorder.py works on macOS: it inserts a library into the process")
if not os.path.exists(LIBRARY):
    sys.exit(f"{LIBRARY} is not built: in the crate's folder, mkdir -p target/inorder && "
             "clang -O2 -ffp-contract=off -dynamiclib -o target/inorder/libinorder.dylib "
             "check/inorder/inorder.c -framework Accelerate")
if len(sys.argv) < 2:
    sys.exit(__doc__.split("\n")[0] + "\n\n    python check/inorder.py <script> [arguments]")

if os.environ.get("DYLD_INSERT_LIBRARIES") != LIBRARY:
    os.execve(sys.executable, [sys.executable, *sys.argv],
              dict(os.environ, DYLD_INSERT_LIBRARIES=LIBRARY))


def contractions_in_order(named, counted):
    """Puts a contraction summed in order in the place of ``numpy.einsum`` for the named
    ones."""
    import numpy

    plain = numpy.einsum
    seen = {}

    def einsum(spec, *operands, **options):
        arrays = [numpy.asarray(o) for o in operands]
        given, arrow, out = spec.replace(" ", "").partition("->")
        terms = given.split(",")
        letters = list(dict.fromkeys("".join(terms)))
        summed = [c for c in letters if c not in out]
        ours = ("all" in named or spec in named) and not (
            options or not arrow or "." in spec or not summed or len(terms) != len(arrays)
            or any(a.dtype != numpy.float64 or a.ndim != len(t) for a, t in zip(arrays, terms))
            or any(len(set(t)) != len(t) for t in terms))
        if counted:
            key = ("*" if ours else " ", spec, tuple(a.shape for a in arrays))
            seen[key] = seen.get(key, 0) + 1
        if not ours:
            return plain(spec, *operands, **options)
        order = summed + list(out)
        product = None
        for term, a in zip(terms, arrays):
            axes = sorted(range(len(term)), key=lambda i: order.index(term[i]))
            held = [term[i] for i in axes]
            sizes = iter(a.transpose(axes).shape)
            a = a.transpose(axes).reshape([next(sizes) if c in held else 1 for c in order])
            product = a if product is None else product * a
        rest = product.shape[len(summed):]
        product = numpy.broadcast_to(product, product.shape).reshape((-1,) + rest)
        rows = numpy.concatenate([numpy.zeros((1,) + rest), product])
        return numpy.add.accumulate(rows, axis=0)[-1]

    numpy.einsum = einsum
    if counted:
        atexit.register(lambda: [print(f"inorder: einsum {k[0]} {k[1]} {k[2]}: {n}",
                                       file=sys.stderr) for k, n in sorted(seen.items())])


named = os.environ.get("INORDER_EINSUM", RECALL)
contractions_in_order(set() if named == "none" else set(filter(None, named.split(";"))),
                      bool(os.environ.get("INORDER_COUNT")))
script = sys.argv[1]
sys.argv = sys.argv[1:]
sys.path.insert(0, os.path.dirname(os.path.abspath(script)))
runpy.run_path(script, run_name="__main__")
