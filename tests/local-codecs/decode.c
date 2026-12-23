#include <avif/avif.h>
#include <webp/decode.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Match the maximum v4 request and surface. Reject overlong input before
// parsing and admit only single-frame, untransformed, eight-bit pictures.
enum { INPUT = 1 << 20, AXIS = 2048, PIXELS = AXIS * AXIS };
static uint8_t data[INPUT + 1];

struct Frame {
    uint32_t width, height;
    uint8_t *rgba;
};

static int reserve(struct Frame *out, uint32_t w, uint32_t h) {
    if (!w || w > AXIS || !h || h > AXIS) return 0;
    out->width = w;
    out->height = h;
    out->rgba = calloc((size_t)w * h, 4);
    return out->rgba != NULL;
}

static int webp(struct Frame *out, size_t len) {
    WebPBitstreamFeatures header;
    if (len < 12 || memcmp(data, "RIFF", 4) || memcmp(data + 8, "WEBP", 4)) return 0;
    uint32_t length = data[4] | data[5] << 8 | data[6] << 16 | (uint32_t)data[7] << 24;
    if (length != len - 8 || WebPGetFeatures(data, len, &header) != VP8_STATUS_OK ||
        header.has_animation || !reserve(out, header.width, header.height)) return 0;
    return WebPDecodeRGBAInto(data, len, out->rgba, (size_t)out->width * out->height * 4,
                              (int)(out->width * 4)) == out->rgba;
}

static int avif(struct Frame *out, size_t len) {
    if (len < 16 || memcmp(data + 4, "ftypavif", 8)) return 0;
    avifDecoder *decoder = avifDecoderCreate();
    if (!decoder) return 0;
    int ok = 0;
    decoder->codecChoice = AVIF_CODEC_CHOICE_DAV1D;
    decoder->maxThreads = 1;
    decoder->imageSizeLimit = PIXELS;
    decoder->imageDimensionLimit = AXIS;
    decoder->imageCountLimit = 1;
    decoder->strictFlags = AVIF_STRICT_ENABLED;
    decoder->ignoreExif = decoder->ignoreXMP = AVIF_TRUE;
    if (avifDecoderSetIOMemory(decoder, data, len) != AVIF_RESULT_OK ||
        avifDecoderParse(decoder) != AVIF_RESULT_OK || decoder->imageCount != 1 ||
        decoder->imageSequenceTrackPresent || decoder->image->depth != 8 ||
        decoder->image->transformFlags || decoder->image->gainMap ||
        !reserve(out, decoder->image->width, decoder->image->height)) goto done;
    // The bitstream can refine container metadata. Recheck the decoded
    // dimensions before handing out the single tightly packed buffer.
    if (avifDecoderNextImage(decoder) != AVIF_RESULT_OK ||
        decoder->image->width != out->width || decoder->image->height != out->height ||
        decoder->image->depth != 8 || decoder->image->transformFlags) goto done;
    avifRGBImage rgb;
    avifRGBImageSetDefaults(&rgb, decoder->image);
    rgb.format = AVIF_RGB_FORMAT_RGBA;
    rgb.alphaPremultiplied = AVIF_FALSE;
    rgb.pixels = out->rgba;
    rgb.rowBytes = out->width * 4;
    ok = avifImageYUVToRGB(decoder->image, &rgb) == AVIF_RESULT_OK;
done:
    avifDecoderDestroy(decoder);
    return ok;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    size_t len = fread(data, 1, sizeof(data), stdin);
    if (!len || len > INPUT || !feof(stdin) || ferror(stdin)) return 2;
    struct Frame out = {0};
    int ok = (!strcmp(argv[1], "webp") && webp(&out, len)) ||
             (!strcmp(argv[1], "avif") && avif(&out, len));
    // Both dimensions fit in 16 bits. Serialize explicitly so native
    // padding and pointers never appear in the reply.
    if (ok) {
        uint8_t header[] = {'R', 'G', 'B', 'A', out.width & 255, out.width >> 8,
                            out.height & 255, out.height >> 8};
        size_t pixels = (size_t)out.width * out.height;
        ok = fwrite(header, 1, sizeof(header), stdout) == sizeof(header) &&
             fwrite(out.rgba, 4, pixels, stdout) == pixels && fflush(stdout) == 0;
    }
    free(out.rgba);
    return ok ? 0 : 2;
}
