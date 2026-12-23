/* The platform's matrix products summed in order: the library `check/inorder.py` inserts.
 *
 * It works on macOS. Inserted into a process (DYLD_INSERT_LIBRARIES), it takes the place of
 * the double precision products NumPy and SciPy import from the Accelerate framework: the
 * dot, matrix-vector, matrix-matrix and rank-k products and the scaled add of the C
 * interface with 64-bit integers (cblas_ddot, cblas_dgemv, cblas_dgemm, cblas_dsyrk,
 * cblas_daxpy), and the dot, matrix-vector and matrix-matrix products of the Fortran
 * interface with 32-bit integers (ddot, dgemv, dgemm). Each output of a product is one sum
 * from 0.0 over the summed index, ascending, a multiply and then an add: the order of NumPy
 * built without BLAS, and the order of the core. With INORDER_COUNT set, the calls are
 * counted and printed when the process ends.
 *
 * Build it in the crate's folder (the flag keeps a multiply and an add apart):
 *
 *     mkdir -p target/inorder
 *     clang -O2 -ffp-contract=off -dynamiclib -o target/inorder/libinorder.dylib \
 *         check/inorder/inorder.c -framework Accelerate
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ROW_MAJOR = 101, COL_MAJOR = 102 };
enum { NO_TRANS = 111, TRANS = 112, CONJ_TRANS = 113 };
enum { UPPER = 121, LOWER = 122 };

static long calls[8];
static const char *NAMES[8] = {
    "cblas_ddot", "cblas_dgemv", "cblas_dgemm", "cblas_dsyrk", "cblas_daxpy",
    "dgemm", "dgemv", "ddot",
};

static void told(void) {
    if (!getenv("INORDER_COUNT")) return;
    for (int k = 0; k < 8; k++) fprintf(stderr, "inorder: %s %ld\n", NAMES[k], calls[k]);
}

__attribute__((constructor)) static void begun(void) { atexit(told); }

/* x[i] of a vector of n entries at increment inc, as BLAS reads it */
static inline const double *at(const double *x, int64_t n, int64_t inc, int64_t i) {
    return inc >= 0 ? x + i * inc : x + (n - 1 - i) * (-inc);
}

static double dot(int64_t n, const double *x, int64_t incx, const double *y, int64_t incy) {
    double s = 0.0;
    for (int64_t i = 0; i < n; i++) s += *at(x, n, incx, i) * *at(y, n, incy, i);
    return s;
}

/* y = alpha * op(A) x + beta * y; A(i, j) = a[i * si + j * sj], m rows and n columns */
static void gemv(int trans, int64_t m, int64_t n, double alpha, const double *a, int64_t si,
                 int64_t sj, const double *x, int64_t incx, double beta, double *y,
                 int64_t incy) {
    int64_t outs = trans ? n : m, ins = trans ? m : n;
    int64_t so = trans ? sj : si, sn = trans ? si : sj;
    if (outs <= 0) return;
    double *acc = calloc((size_t)outs, sizeof(double));
    for (int64_t k = 0; k < ins; k++) {
        double xv = *at(x, ins, incx, k);
        const double *col = a + k * sn;
        if (so == 1) {
            for (int64_t o = 0; o < outs; o++) acc[o] += col[o] * xv;
        } else {
            for (int64_t o = 0; o < outs; o++) acc[o] += col[o * so] * xv;
        }
    }
    for (int64_t o = 0; o < outs; o++) {
        double *out = (double *)at(y, outs, incy, o);
        double v = alpha == 1.0 ? acc[o] : alpha * acc[o];
        *out = beta == 0.0 ? v : v + beta * *out;
    }
    free(acc);
}

/* C = alpha * op(A) op(B) + beta * C, column-major C (m, n), k summed:
 * op(A)(i, l) = a[i * ai + l * al], op(B)(l, j) = b[l * bl + j * bj] */
static void gemm(int64_t m, int64_t n, int64_t k, double alpha, const double *a, int64_t ai,
                 int64_t al, const double *b, int64_t bl, int64_t bj, double beta, double *c,
                 int64_t ldc) {
    if (m <= 0 || n <= 0) return;
    double *acc = malloc((size_t)m * sizeof(double));
    for (int64_t j = 0; j < n; j++) {
        memset(acc, 0, (size_t)m * sizeof(double));
        for (int64_t l = 0; l < k; l++) {
            double bv = b[l * bl + j * bj];
            const double *col = a + l * al;
            if (ai == 1) {
                for (int64_t i = 0; i < m; i++) acc[i] += col[i] * bv;
            } else {
                for (int64_t i = 0; i < m; i++) acc[i] += col[i * ai] * bv;
            }
        }
        double *out = c + j * ldc;
        for (int64_t i = 0; i < m; i++) {
            double v = alpha == 1.0 ? acc[i] : alpha * acc[i];
            out[i] = beta == 0.0 ? v : v + beta * out[i];
        }
    }
    free(acc);
}

static void gemm_colmajor(int ta, int tb, int64_t m, int64_t n, int64_t k, double alpha,
                          const double *a, int64_t lda, const double *b, int64_t ldb,
                          double beta, double *c, int64_t ldc) {
    gemm(m, n, k, alpha, a, ta ? lda : 1, ta ? 1 : lda, b, tb ? ldb : 1, tb ? 1 : ldb, beta,
         c, ldc);
}

/* -- the C interface with 64-bit integers, as NumPy imports it */

double in_cblas_ddot(int64_t n, const double *x, int64_t incx, const double *y, int64_t incy) {
    calls[0]++;
    return dot(n, x, incx, y, incy);
}

void in_cblas_dgemv(int order, int trans, int64_t m, int64_t n, double alpha, const double *a,
                    int64_t lda, const double *x, int64_t incx, double beta, double *y,
                    int64_t incy) {
    calls[1]++;
    int t = trans != NO_TRANS;
    if (order == COL_MAJOR) gemv(t, m, n, alpha, a, 1, lda, x, incx, beta, y, incy);
    else gemv(t, m, n, alpha, a, lda, 1, x, incx, beta, y, incy);
}

void in_cblas_dgemm(int order, int ta, int tb, int64_t m, int64_t n, int64_t k, double alpha,
                    const double *a, int64_t lda, const double *b, int64_t ldb, double beta,
                    double *c, int64_t ldc) {
    calls[2]++;
    int na = ta != NO_TRANS, nb = tb != NO_TRANS;
    if (order == COL_MAJOR) gemm_colmajor(na, nb, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc);
    else gemm_colmajor(nb, na, n, m, k, alpha, b, ldb, a, lda, beta, c, ldc);
}

void in_cblas_dsyrk(int order, int uplo, int trans, int64_t n, int64_t k, double alpha,
                    const double *a, int64_t lda, double beta, double *c, int64_t ldc) {
    calls[3]++;
    /* A(i, l) of the n by k operand whose rows are multiplied with each other */
    int t = trans != NO_TRANS;
    int64_t si, sl;
    if (order == COL_MAJOR) { si = t ? lda : 1; sl = t ? 1 : lda; }
    else { si = t ? 1 : lda; sl = t ? lda : 1; }
    for (int64_t i = 0; i < n; i++) {
        for (int64_t j = 0; j < n; j++) {
            int upper = i <= j;
            if ((uplo == UPPER) != upper && i != j) continue;
            double s = 0.0;
            for (int64_t l = 0; l < k; l++) s += a[i * si + l * sl] * a[j * si + l * sl];
            double *out = order == COL_MAJOR ? c + i + j * ldc : c + i * ldc + j;
            double v = alpha == 1.0 ? s : alpha * s;
            *out = beta == 0.0 ? v : v + beta * *out;
        }
    }
}

void in_cblas_daxpy(int64_t n, double alpha, const double *x, int64_t incx, double *y,
                    int64_t incy) {
    calls[4]++;
    for (int64_t i = 0; i < n; i++) {
        double *out = (double *)at(y, n, incy, i);
        *out = *out + alpha * *at(x, n, incx, i);
    }
}

/* -- the Fortran interface with 32-bit integers, as SciPy imports it */

void in_dgemm(const char *ta, const char *tb, const int *m, const int *n, const int *k,
              const double *alpha, const double *a, const int *lda, const double *b,
              const int *ldb, const double *beta, double *c, const int *ldc) {
    calls[5]++;
    int na = !(*ta == 'N' || *ta == 'n'), nb = !(*tb == 'N' || *tb == 'n');
    gemm_colmajor(na, nb, *m, *n, *k, *alpha, a, *lda, b, *ldb, *beta, c, *ldc);
}

void in_dgemv(const char *trans, const int *m, const int *n, const double *alpha,
              const double *a, const int *lda, const double *x, const int *incx,
              const double *beta, double *y, const int *incy) {
    calls[6]++;
    int t = !(*trans == 'N' || *trans == 'n');
    gemv(t, *m, *n, *alpha, a, 1, *lda, x, *incx, *beta, y, *incy);
}

double in_ddot(const int *n, const double *x, const int *incx, const double *y,
               const int *incy) {
    calls[7]++;
    return dot(*n, x, *incx, y, *incy);
}

/* -- what they take the place of */

extern double to_cblas_ddot(void) __asm("_cblas_ddot$NEWLAPACK$ILP64");
extern void to_cblas_dgemv(void) __asm("_cblas_dgemv$NEWLAPACK$ILP64");
extern void to_cblas_dgemm(void) __asm("_cblas_dgemm$NEWLAPACK$ILP64");
extern void to_cblas_dsyrk(void) __asm("_cblas_dsyrk$NEWLAPACK$ILP64");
extern void to_cblas_daxpy(void) __asm("_cblas_daxpy$NEWLAPACK$ILP64");
extern void to_dgemm(void) __asm("_dgemm$NEWLAPACK");
extern void to_dgemv(void) __asm("_dgemv$NEWLAPACK");
extern double to_ddot(void) __asm("_ddot$NEWLAPACK");

typedef struct { const void *replacement; const void *replacee; } interpose_t;

__attribute__((used)) static const interpose_t interposed[]
    __attribute__((section("__DATA,__interpose"))) = {
    { (const void *)in_cblas_ddot, (const void *)to_cblas_ddot },
    { (const void *)in_cblas_dgemv, (const void *)to_cblas_dgemv },
    { (const void *)in_cblas_dgemm, (const void *)to_cblas_dgemm },
    { (const void *)in_cblas_dsyrk, (const void *)to_cblas_dsyrk },
    { (const void *)in_cblas_daxpy, (const void *)to_cblas_daxpy },
    { (const void *)in_dgemm, (const void *)to_dgemm },
    { (const void *)in_dgemv, (const void *)to_dgemv },
    { (const void *)in_ddot, (const void *)to_ddot },
};
