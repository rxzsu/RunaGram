package media

import (
	"bytes"
	"encoding/binary"
	"testing"
)

func encodeVINTSize(n int) []byte {
	return []byte{0x80 | byte(n)}
}

func wrapEBML(id []byte, payload []byte) []byte {
	var buf bytes.Buffer
	buf.Write(id)
	buf.Write(encodeVINTSize(len(payload)))
	buf.Write(payload)
	return buf.Bytes()
}

func TestWebmOpusToOgg(t *testing.T) {
	// Build minimal WebM with 1 A_OPUS track and 2 SimpleBlock Opus packets.
	opusHead := buildOpusHead(nil, 1)

	trackEntry := bytes.Join([][]byte{
		wrapEBML([]byte{0xD7}, []byte{1}),                // TrackNumber = 1
		wrapEBML([]byte{0x83}, []byte{2}),                // TrackType = audio (2)
		wrapEBML([]byte{0x86}, []byte("A_OPUS")),         // CodecID
		wrapEBML([]byte{0x63, 0xA2}, opusHead),           // CodecPrivate
		wrapEBML([]byte{0xE1}, wrapEBML([]byte{0x9F}, []byte{1})), // Audio.Channels = 1
	}, nil)
	tracks := wrapEBML([]byte{0x16, 0x54, 0xAE, 0x6B}, wrapEBML([]byte{0xAE}, trackEntry))

	// Opus TOC 0xFC = CELT-only, 20ms, mono, 1 frame.
	pkt1 := []byte{0xFC, 0x01, 0x02, 0x03}
	pkt2 := []byte{0xFC, 0x04, 0x05, 0x06}
	sb1 := append([]byte{0x81, 0x00, 0x00, 0x00}, pkt1...)
	sb2 := append([]byte{0x81, 0x00, 0x14, 0x00}, pkt2...)
	cluster := wrapEBML([]byte{0x1F, 0x43, 0xB6, 0x75}, append(
		wrapEBML([]byte{0xA3}, sb1),
		wrapEBML([]byte{0xA3}, sb2)...,
	))

	segment := wrapEBML([]byte{0x18, 0x53, 0x80, 0x67}, append(tracks, cluster...))
	ebmlHeader := wrapEBML([]byte{0x1A, 0x45, 0xDF, 0xA3}, wrapEBML([]byte{0x42, 0x86}, []byte{1}))
	webm := append(ebmlHeader, segment...)

	ogg, err := WebmOpusToOgg(webm)
	if err != nil {
		t.Fatalf("WebmOpusToOgg failed: %v", err)
	}
	if !bytes.HasPrefix(ogg, []byte("OggS")) {
		t.Fatalf("expected OggS magic header")
	}
	if !bytes.Contains(ogg, []byte("OpusHead")) {
		t.Fatalf("expected OpusHead packet")
	}
	if !bytes.Contains(ogg, []byte("OpusTags")) {
		t.Fatalf("expected OpusTags packet")
	}

	// Verify all pages have valid OggS magic, CRC, and BOS/EOS flags.
	pos := 0
	pages := 0
	for pos < len(ogg) {
		if pos+27 > len(ogg) || string(ogg[pos:pos+4]) != "OggS" {
			t.Fatalf("invalid OggS page at offset %d", pos)
		}
		headerType := ogg[pos+5]
		if pages == 0 && headerType&0x02 == 0 {
			t.Fatalf("first page missing BOS flag")
		}
		segCount := int(ogg[pos+26])
		hdrLen := 27 + segCount
		bodyLen := 0
		for i := 0; i < segCount; i++ {
			bodyLen += int(ogg[pos+27+i])
		}
		hdr := append([]byte(nil), ogg[pos:pos+hdrLen]...)
		body := ogg[pos+hdrLen : pos+hdrLen+bodyLen]
		gotCRC := binary.LittleEndian.Uint32(hdr[22:26])
		hdr[22], hdr[23], hdr[24], hdr[25] = 0, 0, 0, 0
		wantCRC := oggCRC32(hdr, body)
		if gotCRC != wantCRC {
			t.Fatalf("page %d CRC mismatch: got %x want %x", pages, gotCRC, wantCRC)
		}
		pos += hdrLen + bodyLen
		pages++
		if pos == len(ogg) && headerType&0x04 == 0 {
			t.Fatalf("last page missing EOS flag")
		}
	}
	if pages != 3 {
		t.Fatalf("expected 3 pages (head, tags, audio), got %d", pages)
	}
}
