/* noobs-av2-enc.dll e noobs-av2-dec.dll: o AV2 do NoOBS (experimental).
 *
 * O codificador SVT-AV2 (NB_ENC) e o decodificador AVM (NB_DEC) atras de poucas funcoes fixas. O
 * NoOBS so conhece estas funcoes: uma versao nova do SVT-AV2 ou do AVM pede so recompilar estas
 * DLLs, nunca o NoOBS. Mudou a assinatura ou o sentido de alguma: suba NB_AV2_API (o NoOBS recusa
 * a DLL de outro numero e a opcao some da tela).
 *
 * Sao DUAS porque os dois projetos tem funcoes internas de mesmo nome (av2_tile_init...): numa DLL
 * so, um chamaria a do outro.
 *
 * Um quadro mostrado = um pacote. O SVT-AV2 devolve um pacote VAZIO para o quadro que o
 * decodificador mostra sozinho ("implicito"); aqui ele vira um pacote so com o delimitador
 * temporal (2 bytes), que guarda o instante do quadro no arquivo.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef NB_ENC
#define NB_ALLOC_IMPL
#include "nb_alloc.h"
#include "svt_av2_enc.h"
#ifdef _WIN32
#include <windows.h>
#else
#include <errno.h>
#include <time.h>
#include <unistd.h>
#endif
#else
#include "avm/avm_decoder.h"
#include "avm/avmdx.h"
#endif

#ifdef _WIN32
#define NB_API __declspec(dllexport)
#else
#define NB_API __attribute__((visibility("default")))
#endif

/* 2: a DLL que codifica encerra o PROCESSO sem memoria; so pode rodar no processo do codificador. */
#define NB_AV2_API 2

/* OBU de delimitador temporal: tamanho 1, tipo 2. */
static const uint8_t TEMPORAL_DELIMITER[2] = {0x01, 0x08};

NB_API int nb_av2_api(void) { return NB_AV2_API; }

#ifdef NB_ENC

NB_API const char* nb_av2_version(void) { return svt_av2_get_version(); }

/* ---- memoria (ver nb_alloc.h) ---- */

/* Quanto espera a memoria voltar: abrindo, pouco (nao ha trabalho a perder, e ela pode nunca
 * bastar); no meio de uma exportacao, o quanto for (quem exporta avisa e deixa cancelar).
 * NB_AV2_ALLOC_WAIT_MS troca as duas (testes). */
#define WAIT_OPEN_MS 10000
#define WAIT_FOREVER (-1)
#define WAIT_STEP_MS 50
static volatile int g_wait_ms = WAIT_OPEN_MS;

/* Quantas threads esperam memoria agora. */
#ifdef _WIN32
static volatile LONG g_waiting = 0;
#define WAITING_ADD(n) InterlockedExchangeAdd(&g_waiting, n)
#else
static volatile int g_waiting = 0;
#define WAITING_ADD(n) __sync_fetch_and_add(&g_waiting, n)
#endif

/* 1 = o codificador esta parado esperando memoria. */
NB_API int nb_av2_enc_waiting(void) { return WAITING_ADD(0) > 0; }

static void set_wait(int ms) {
    const char* v = getenv("NB_AV2_ALLOC_WAIT_MS");
    g_wait_ms     = v ? atoi(v) : ms;
}

/* Espera um passo; estourado o tempo, encerra o processo (nao volta). */
static void wait_memory(int* waited) {
    if (!*waited) {
        WAITING_ADD(1);
    }
    if (g_wait_ms != WAIT_FOREVER && *waited >= g_wait_ms) {
#ifdef _WIN32
        /* Nao o exit: as outras threads estao no meio de alocacoes e ele poderia travar. */
        TerminateProcess(GetCurrentProcess(), NB_EXIT_NO_MEMORY);
#else
        _exit(NB_EXIT_NO_MEMORY);
#endif
    }
#ifdef _WIN32
    Sleep(WAIT_STEP_MS);
#else
    struct timespec t = {0, WAIT_STEP_MS * 1000000L};
    nanosleep(&t, NULL);
#endif
    /* Esperando sem limite, o contador para num teto: so importa que nao seja mais zero. */
    if (*waited < 1000000) {
        *waited += WAIT_STEP_MS;
    }
}

/* A memoria veio. */
static void wait_over(int waited) {
    if (waited) {
        WAITING_ADD(-1);
    }
}

void* nb_malloc(size_t size) {
    void* p;
    int   waited = 0;
    while (!(p = malloc(size)) && size) {
        wait_memory(&waited);
    }
    wait_over(waited);
    return p;
}

void* nb_calloc(size_t count, size_t size) {
    void* p;
    int   waited = 0;
    while (!(p = calloc(count, size)) && count && size) {
        wait_memory(&waited);
    }
    wait_over(waited);
    return p;
}

void* nb_realloc(void* old, size_t size) {
    void* p;
    int   waited = 0;
    while (!(p = realloc(old, size)) && size) {
        wait_memory(&waited);
    }
    wait_over(waited);
    return p;
}

#ifdef _WIN32
void* nb_aligned_malloc(size_t size, size_t align) {
    void* p;
    int   waited = 0;
    while (!(p = _aligned_malloc(size, align)) && size) {
        wait_memory(&waited);
    }
    wait_over(waited);
    return p;
}

/* As threads do SVT-AV2 nascem com a pilha inteira reservada: ela tambem cresce pedindo memoria, e
 * sem memoria o processo caia com estouro de pilha (0xC00000FD). */
#define THREAD_STACK (1 << 20)

HANDLE WINAPI nb_create_thread(LPSECURITY_ATTRIBUTES sec, SIZE_T stack, LPTHREAD_START_ROUTINE fn, LPVOID ctx, DWORD flags,
                               LPDWORD id) {
    HANDLE t;
    int    waited = 0;
    while (!(t = CreateThread(sec, stack > THREAD_STACK ? stack : THREAD_STACK, fn, ctx, flags, id))) {
        DWORD e = GetLastError();
        if (e != ERROR_NOT_ENOUGH_MEMORY && e != ERROR_COMMITMENT_LIMIT && e != ERROR_NO_SYSTEM_RESOURCES) {
            break;
        }
        wait_memory(&waited);
    }
    wait_over(waited);
    return t;
}
#else
int nb_posix_memalign(void** out, size_t align, size_t size) {
    int r, waited = 0;
    while ((r = posix_memalign(out, align, size)) == ENOMEM) {
        wait_memory(&waited);
    }
    wait_over(waited);
    return r;
}
#endif

/* ---- mensagens do SVT-AV2 (iriam para o stderr) ---- */
static char g_last_error[512];

static void on_log(void* ctx, SvtAv2LogLevel level, const char* tag, const char* fmt, va_list args) {
    (void)ctx;
    (void)tag;
    if (level == SVT_AV2_LOG_ERROR || level == SVT_AV2_LOG_FATAL) {
        vsnprintf(g_last_error, sizeof(g_last_error), fmt, args);
    }
}

/* O ultimo erro do codificador (vazio se nao houve). */
NB_API const char* nb_av2_last_error(void) { return g_last_error; }

/* ---- codificador ---- */
typedef struct {
    SvtComponentType*    handle;
    SvtBufferHeaderType* out; /* o pacote entregue, devolvido na proxima chamada */
    SvtBufferHeaderType* header;
    int                  inited, eos_sent, done;
    uint32_t             frame_bytes;
} Enc;

static void enc_release(Enc* e) {
    if (e->out) {
        svt_av2_enc_release_out_buffer(&e->out);
        e->out = NULL;
    }
}

NB_API void nb_av2_enc_close(void* h) {
    Enc* e = (Enc*)h;
    if (!e) {
        return;
    }
    enc_release(e);
    if (e->header) {
        svt_av2_enc_stream_header_release(e->header);
    }
    if (e->handle) {
        if (e->inited) {
            svt_av2_enc_deinit(e->handle);
        }
        svt_av2_enc_deinit_handle(e->handle);
    }
    free(e);
}

/* `crf`: 0 (melhor) a 255. `keyint`: quadros entre os quadros-chave. NULL = nao abriu. */
NB_API void* nb_av2_enc_open(int width, int height, int fps, int crf, int keyint) {
    g_last_error[0] = 0;
    set_wait(WAIT_OPEN_MS);
    svt_av2_set_log_callback(on_log, NULL);
    Enc* e = (Enc*)calloc(1, sizeof(Enc));
    if (!e) {
        return NULL;
    }
    e->frame_bytes = (uint32_t)(width * height + 2 * ((width + 1) / 2) * ((height + 1) / 2));
    SvtAv2EncConfiguration* cfg = (SvtAv2EncConfiguration*)calloc(1, sizeof(*cfg));
    if (!cfg || svt_av2_enc_init_handle(&e->handle, cfg) != SVT_ErrorNone) {
        free(cfg);
        nb_av2_enc_close(e);
        return NULL;
    }
    const struct {
        const char* name;
        int         value;
    } opts[] = {
        {"width", width},   {"height", height},     {"fps-num", fps}, {"fps-denom", 1},
        {"input-depth", 8}, {"preset", 5},          {"crf", crf},     {"keyint", keyint},
        {"irefresh-type", 2} /* GOP fechado: da para comecar em qualquer quadro-chave */
    };
    int ok = 1;
    for (size_t i = 0; ok && i < sizeof(opts) / sizeof(opts[0]); i++) {
        char v[16];
        snprintf(v, sizeof(v), "%d", opts[i].value);
        if (svt_av2_enc_parse_parameter(cfg, opts[i].name, v) != SVT_ErrorNone) {
            snprintf(g_last_error, sizeof(g_last_error), "parametro %s=%s recusado", opts[i].name, v);
            ok = 0;
        }
    }
    ok = ok && svt_av2_enc_set_parameter(e->handle, cfg) == SVT_ErrorNone;
    if (ok) {
        ok        = svt_av2_enc_init(e->handle) == SVT_ErrorNone;
        e->inited = 1;
    }
    ok = ok && svt_av2_enc_stream_header(e->handle, &e->header) == SVT_ErrorNone;
    free(cfg);
    if (!ok) {
        nb_av2_enc_close(e);
        return NULL;
    }
    set_wait(WAIT_FOREVER);
    return e;
}

/* O cabecalho da sequencia (vai no CodecPrivate do MKV). Vale ate o close. */
NB_API int nb_av2_enc_header(void* h, const uint8_t** data, int* size) {
    Enc* e = (Enc*)h;
    *data  = e->header->p_buffer;
    *size  = (int)e->header->n_filled_len;
    return 0;
}

/* Um quadro YUV 4:2:0 de 8 bits (copiado). `planes` NULL = acabou. 0 = ok. */
NB_API int nb_av2_enc_send(void* h, const uint8_t* const* planes, const int* strides, int64_t pts) {
    Enc*                e   = (Enc*)h;
    SvtBufferHeaderType pic;
    memset(&pic, 0, sizeof(pic));
    pic.size     = sizeof(pic);
    pic.pic_type = SVT_AV2_INVALID_PICTURE; /* o codificador decide */
    if (!planes) {
        if (e->eos_sent) {
            return 0;
        }
        e->eos_sent = 1;
        pic.flags   = SVT_BUFFERFLAG_EOS;
        return svt_av2_enc_send_picture(e->handle, &pic) == SVT_ErrorNone ? 0 : -1;
    }
    SvtIOFormat io;
    memset(&io, 0, sizeof(io));
    io.luma          = (uint8_t*)planes[0];
    io.cb            = (uint8_t*)planes[1];
    io.cr            = (uint8_t*)planes[2];
    io.y_stride      = (uint32_t)strides[0];
    io.cb_stride     = (uint32_t)strides[1];
    io.cr_stride     = (uint32_t)strides[2];
    pic.p_buffer     = (uint8_t*)&io;
    pic.n_filled_len = e->frame_bytes;
    pic.pts          = pts;
    return svt_av2_enc_send_picture(e->handle, &pic) == SVT_ErrorNone ? 0 : -1;
}

/* 1 = saiu um pacote (os dados valem ate a proxima chamada), 0 = nada pronto agora,
 * 2 = acabou, -1 = erro. Nunca espera. */
NB_API int nb_av2_enc_receive(void* h, const uint8_t** data, int* size, int64_t* pts, int* key) {
    Enc* e = (Enc*)h;
    enc_release(e);
    if (e->done) {
        return 2;
    }
    SvtErrorType r = svt_av2_enc_get_packet(e->handle, &e->out, 0);
    if (r == SVT_NoErrorEmptyQueue || (r == SVT_ErrorNone && !e->out)) {
        e->out = NULL;
        return 0;
    }
    if (r != SVT_ErrorNone) {
        e->out = NULL;
        return -1;
    }
    if (e->out->flags & SVT_BUFFERFLAG_EOS) {
        e->done = 1;
        if (!e->out->n_filled_len && !(e->out->flags & SVT_BUFFERFLAG_IMPLICIT_FRAME)) {
            return 2;
        }
    }
    *pts = e->out->pts;
    if (e->out->flags & SVT_BUFFERFLAG_IMPLICIT_FRAME) {
        *data = TEMPORAL_DELIMITER;
        *size = sizeof(TEMPORAL_DELIMITER);
        *key  = 0;
    } else {
        *data = e->out->p_buffer;
        *size = (int)e->out->n_filled_len;
        *key  = e->out->pic_type == SVT_AV2_KEY_PICTURE;
    }
    return 1;
}

#else /* NB_DEC */

NB_API const char* nb_av2_version(void) { return avm_codec_version_str(); }

/* ---- decodificador ---- */
typedef struct Pic {
    struct Pic* next;
    int         w, h;
    uint8_t     data[1]; /* Y, U e V de 8 bits, sem folga entre as linhas */
} Pic;

typedef struct {
    avm_codec_ctx_t ctx;
    int             open, threads, draining;
    int64_t*        pts; /* instantes ainda sem quadro, em ordem crescente */
    int             n_pts, cap_pts;
    Pic *           first, *last, *cur;
} Dec;

static int dec_open(Dec* d) {
    avm_codec_dec_cfg_t cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.threads = (unsigned)d->threads;
    if (avm_codec_dec_init(&d->ctx, avm_codec_av2_dx(), &cfg, 0) != AVM_CODEC_OK) {
        return 0;
    }
    avm_codec_control(&d->ctx, AV2D_SET_ROW_MT, 1);
    d->open = 1;
    return 1;
}

static void dec_clear(Dec* d) {
    while (d->first) {
        Pic* n = d->first->next;
        free(d->first);
        d->first = n;
    }
    free(d->cur);
    d->last = d->cur = NULL;
    d->n_pts         = 0;
    d->draining      = 0;
    if (d->open) {
        avm_codec_destroy(&d->ctx);
        d->open = 0;
    }
}

NB_API void nb_av2_dec_close(void* h) {
    Dec* d = (Dec*)h;
    if (d) {
        dec_clear(d);
        free(d->pts);
        free(d);
    }
}

NB_API void* nb_av2_dec_open(int threads) {
    Dec* d = (Dec*)calloc(1, sizeof(Dec));
    if (!d) {
        return NULL;
    }
    d->threads = threads < 1 ? 1 : threads > 64 ? 64 : threads;
    if (!dec_open(d)) {
        nb_av2_dec_close(d);
        return NULL;
    }
    return d;
}

/* Depois de um salto no arquivo: esquece tudo; o proximo pacote e um quadro-chave. 0 = ok. */
NB_API int nb_av2_dec_reset(void* h) {
    Dec* d = (Dec*)h;
    dec_clear(d);
    return dec_open(d) ? 0 : -1;
}

static int push_pts(Dec* d, int64_t pts) {
    if (d->n_pts == d->cap_pts) {
        int      cap = d->cap_pts ? d->cap_pts * 2 : 64;
        int64_t* p   = (int64_t*)realloc(d->pts, (size_t)cap * sizeof(*p));
        if (!p) {
            return 0;
        }
        d->pts     = p;
        d->cap_pts = cap;
    }
    int i = d->n_pts++;
    for (; i > 0 && d->pts[i - 1] > pts; i--) {
        d->pts[i] = d->pts[i - 1];
    }
    d->pts[i] = pts;
    return 1;
}

static int take_images(Dec* d) {
    avm_codec_iter_t it = NULL;
    avm_image_t*     img;
    while ((img = avm_codec_get_frame(&d->ctx, &it)) != NULL) {
        const int w = (int)img->d_w, h = (int)img->d_h, cw = (w + 1) / 2, ch = (h + 1) / 2;
        if (w <= 0 || h <= 0 || (!img->monochrome && (img->x_chroma_shift != 1 || img->y_chroma_shift != 1))) {
            return -1;
        }
        Pic* p = (Pic*)malloc(sizeof(Pic) + (size_t)w * h + 2 * (size_t)cw * ch);
        if (!p) {
            return -1;
        }
        p->next = NULL;
        p->w    = w;
        p->h    = h;
        const int wide = (img->fmt & AVM_IMG_FMT_HIGHBITDEPTH) != 0;
        const int sh   = img->bit_depth > 8 ? (int)img->bit_depth - 8 : 0;
        uint8_t*  o    = p->data;
        for (int k = 0; k < 3; k++) {
            const int pw = k ? cw : w, ph = k ? ch : h;
            if (k && img->monochrome) {
                memset(o, 128, (size_t)pw * ph);
                o += (size_t)pw * ph;
                continue;
            }
            for (int y = 0; y < ph; y++, o += pw) {
                const uint8_t* s = img->planes[k] + (ptrdiff_t)y * img->stride[k];
                if (!wide) {
                    memcpy(o, s, (size_t)pw);
                } else {
                    const uint16_t* s16  = (const uint16_t*)s;
                    const int       half = sh ? 1 << (sh - 1) : 0;
                    for (int x = 0; x < pw; x++) {
                        const int v = (s16[x] + half) >> sh;
                        o[x]        = (uint8_t)(v > 255 ? 255 : v);
                    }
                }
            }
        }
        if (d->last) {
            d->last->next = p;
        } else {
            d->first = p;
        }
        d->last = p;
    }
    return 0;
}

/* Um pacote do arquivo; `data` NULL = acabou (solta o que falta). 0 = ok, -1 = recusado. */
NB_API int nb_av2_dec_send(void* h, const uint8_t* data, int size, int64_t pts) {
    Dec* d = (Dec*)h;
    if (!d->open) {
        return -1;
    }
    d->draining = !data;
    if (data) {
        if (!push_pts(d, pts)) {
            return -1;
        }
        if (size <= (int)sizeof(TEMPORAL_DELIMITER)) {
            return 0; /* so o instante de um quadro implicito */
        }
    }
    const avm_codec_err_t r = avm_codec_decode(&d->ctx, data, data ? (size_t)size : 0, NULL);
    if (take_images(d) < 0) {
        return -1;
    }
    return r == AVM_CODEC_OK ? 0 : -1;
}

/* 1 = um quadro YUV 4:2:0 de 8 bits (vale ate a proxima chamada), 0 = nenhum pronto. */
NB_API int nb_av2_dec_receive(void* h, const uint8_t** planes, int* strides, int* w, int* ht, int64_t* pts) {
    Dec* d = (Dec*)h;
    free(d->cur);
    d->cur = NULL;
    /* O quadro implicito sai do decodificador antes do pacote que traz o instante dele: espera. */
    if (!d->first || (!d->n_pts && !d->draining)) {
        return 0;
    }
    d->cur = d->first;
    *pts   = INT64_MIN;
    if (d->n_pts) {
        *pts = d->pts[0];
        memmove(d->pts, d->pts + 1, (size_t)--d->n_pts * sizeof(*d->pts));
    }
    d->first = d->cur->next;
    if (!d->first) {
        d->last = NULL;
    }
    const int cw = (d->cur->w + 1) / 2, ch = (d->cur->h + 1) / 2;
    planes[0]  = d->cur->data;
    planes[1]  = planes[0] + (size_t)d->cur->w * d->cur->h;
    planes[2]  = planes[1] + (size_t)cw * ch;
    strides[0] = d->cur->w;
    strides[1] = strides[2] = cw;
    *w                      = d->cur->w;
    *ht                     = d->cur->h;
    return 1;
}

#endif
