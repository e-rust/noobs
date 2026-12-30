/* Incluido a forca em cada .c do SVT-AV2 (/FI no MSVC, -include no GCC; ver LEIAME.md): troca as
 * alocacoes dele pelas de noobs_av2.c.
 *
 * O SVT-AV2 usa varias alocacoes por quadro sem conferir se deram certo (SVT_CALLOC_NO_CHECK): com
 * a memoria do Windows no limite, escrevia no endereco 0 e o programa caia. As daqui esperam a
 * memoria voltar; ao abrir, se ela nao volta logo, encerram o processo do codificador com
 * NB_EXIT_NO_MEMORY.
 */
#ifndef NB_ALLOC_H
#define NB_ALLOC_H

/* Antes das macros: as declaracoes do sistema ficam como sao. */
#include <stdlib.h>
#ifdef _WIN32
#include <malloc.h>
#endif

/* O codigo de saida do processo sem memoria (o mesmo de rust\src\ffi\av2.rs). */
#define NB_EXIT_NO_MEMORY 12

#ifdef __cplusplus
extern "C" {
#endif
void* nb_malloc(size_t size);
void* nb_calloc(size_t count, size_t size);
void* nb_realloc(void* p, size_t size);
#ifdef _WIN32
void* nb_aligned_malloc(size_t size, size_t align);
#else
int nb_posix_memalign(void** out, size_t align, size_t size);
#endif
#ifdef __cplusplus
}
#endif

#ifndef NB_ALLOC_IMPL
#define malloc(size) nb_malloc(size)
#define calloc(count, size) nb_calloc(count, size)
#define realloc(p, size) nb_realloc(p, size)
#ifdef _WIN32
#undef _aligned_malloc
#define _aligned_malloc(size, align) nb_aligned_malloc(size, align)
/* Sem os parametros: a declaracao do windows.h, que vem depois, passa a ser a da nossa (o LNK4217
 * ao ligar a DLL e por isso). */
#define CreateThread nb_create_thread
#else
#define posix_memalign(out, align, size) nb_posix_memalign(out, align, size)
#endif
#endif

#endif
