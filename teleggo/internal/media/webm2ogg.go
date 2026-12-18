package media

import (
	"bytes"
	"encoding/binary"
	"errors"
	"fmt"
	"math/rand"
)

// EBML / Matroska element IDs (raw byte form).
const (
	ebmlIDHeader      uint64 = 0x1A45DFA3
	ebmlIDSegment     uint64 = 0x18538067
	ebmlIDTracks      uint64 = 0x1654AE6B
	ebmlIDTrackEntry  uint64 = 0xAE
	ebmlIDTrackNumber uint64 = 0xD7
	ebmlIDTrackType   uint64 = 0x83
	ebmlIDCodecID     uint64 = 0x86
	ebmlIDCodecPriv   uint64 = 0x63A2
	ebmlIDAudio       uint64 = 0xE1
	ebmlIDChannels    uint64 = 0x9F
	ebmlIDCluster     uint64 = 0x1F43B675
	ebmlIDSimpleBlock uint64 = 0xA3
	ebmlIDBlockGroup  uint64 = 0xA0
	ebmlIDBlock       uint64 = 0xA1
)

// WebmOpusToOgg extracts raw Opus packets from a WebM/Matroska container
// (as produced by Chromium/WebView2 MediaRecorder) and remuxes them into an
// RFC 7845 / RFC 3533 OGG/Opus stream suitable for Telegram voice notes.
func WebmOpusToOgg(webm []byte) ([]byte, error) {
	if len(webm) < 4 || webm[0] != 0x1A || webm[1] != 0x45 || webm[2] != 0xDF || webm[3] != 0xA3 {
		return nil, errors.New("not an EBML/WebM file")
	}

	var (
		opusTrackNum uint64
		codecPrivate []byte
		channels     uint64 = 1
		packets      [][]byte
	)

	// Walk top-level EBML elements to find Segment.
	pos := 0
	for pos < len(webm) {
		id, idLen, err := readEBMLID(webm, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(webm, pos+idLen)
		if err != nil {
			break
		}
		dataStart := pos + idLen + sizeLen
		dataEnd := len(webm)
		if !unknownSize && dataStart+int(size) <= len(webm) {
			dataEnd = dataStart + int(size)
		}

		if id == ebmlIDSegment {
			parseSegment(webm[dataStart:dataEnd], &opusTrackNum, &codecPrivate, &channels, &packets)
		}
		if unknownSize {
			break
		}
		pos = dataEnd
	}

	if len(packets) == 0 {
		return nil, errors.New("no Opus audio packets found in WebM")
	}

	opusHead := buildOpusHead(codecPrivate, channels)
	opusTags := buildOpusTags("TelegGo")

	return muxOggOpus(opusHead, opusTags, packets), nil
}

func parseSegment(data []byte, opusTrackNum *uint64, codecPrivate *[]byte, channels *uint64, packets *[][]byte) {
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && int(size) >= 0 && start+int(size) <= len(data) {
			end = start + int(size)
		}

		switch id {
		case ebmlIDTracks:
			parseTracks(data[start:end], opusTrackNum, codecPrivate, channels)
		case ebmlIDCluster:
			parseCluster(data[start:end], *opusTrackNum, packets)
		}

		if unknownSize {
			// For unknown-size Cluster (common in MediaRecorder output), stop at
			// next top-level Cluster or end of segment.
			if id == ebmlIDCluster {
				break
			}
			break
		}
		pos = end
	}
}

func parseTracks(data []byte, opusTrackNum *uint64, codecPrivate *[]byte, channels *uint64) {
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && start+int(size) <= len(data) {
			end = start + int(size)
		}
		if id == ebmlIDTrackEntry {
			tn, cp, ch, isOpus := parseTrackEntry(data[start:end])
			if isOpus {
				*opusTrackNum = tn
				if len(cp) > 0 {
					*codecPrivate = cp
				}
				if ch > 0 {
					*channels = ch
				}
			}
		}
		if unknownSize {
			break
		}
		pos = end
	}
}

func parseTrackEntry(data []byte) (trackNum uint64, codecPriv []byte, channels uint64, isOpus bool) {
	var trackType uint64
	var codecID string
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && start+int(size) <= len(data) {
			end = start + int(size)
		}
		val := data[start:end]
		switch id {
		case ebmlIDTrackNumber:
			trackNum = readUint(val)
		case ebmlIDTrackType:
			trackType = readUint(val)
		case ebmlIDCodecID:
			codecID = string(val)
		case ebmlIDCodecPriv:
			codecPriv = append([]byte(nil), val...)
		case ebmlIDAudio:
			ch := parseAudio(val)
			if ch > 0 {
				channels = ch
			}
		}
		if unknownSize {
			break
		}
		pos = end
	}
	// trackType 2 = audio
	isOpus = codecID == "A_OPUS" && (trackType == 0 || trackType == 2)
	return
}

func parseAudio(data []byte) uint64 {
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && start+int(size) <= len(data) {
			end = start + int(size)
		}
		if id == ebmlIDChannels {
			return readUint(data[start:end])
		}
		if unknownSize {
			break
		}
		pos = end
	}
	return 0
}

func parseCluster(data []byte, opusTrackNum uint64, packets *[][]byte) {
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && start+int(size) <= len(data) {
			end = start + int(size)
		}

		switch id {
		case ebmlIDSimpleBlock:
			extractBlockPackets(data[start:end], opusTrackNum, packets)
		case ebmlIDBlockGroup:
			parseBlockGroup(data[start:end], opusTrackNum, packets)
		case ebmlIDCluster:
			// Nested/consecutive unknown-size cluster boundary.
			parseCluster(data[start:end], opusTrackNum, packets)
		}

		if unknownSize {
			break
		}
		pos = end
	}
}

func parseBlockGroup(data []byte, opusTrackNum uint64, packets *[][]byte) {
	pos := 0
	for pos < len(data) {
		id, idLen, err := readEBMLID(data, pos)
		if err != nil {
			break
		}
		size, sizeLen, unknownSize, err := readEBMLSize(data, pos+idLen)
		if err != nil {
			break
		}
		start := pos + idLen + sizeLen
		end := len(data)
		if !unknownSize && start+int(size) <= len(data) {
			end = start + int(size)
		}
		if id == ebmlIDBlock {
			extractBlockPackets(data[start:end], opusTrackNum, packets)
		}
		if unknownSize {
			break
		}
		pos = end
	}
}

func extractBlockPackets(block []byte, opusTrackNum uint64, packets *[][]byte) {
	if len(block) < 4 {
		return
	}
	trackNum, tnLen, _, err := readEBMLSize(block, 0)
	if err != nil {
		return
	}
	if opusTrackNum != 0 && trackNum != opusTrackNum {
		return
	}
	// Skip 2-byte relative timestamp + 1-byte flags
	hdrEnd := tnLen + 3
	if hdrEnd > len(block) {
		return
	}
	flags := block[tnLen+2]
	lacing := (flags >> 1) & 0x03
	payload := block[hdrEnd:]
	if len(payload) == 0 {
		return
	}

	switch lacing {
	case 0: // No lacing
		pkt := append([]byte(nil), payload...)
		*packets = append(*packets, pkt)
	case 1: // Xiph lacing
		count := int(payload[0]) + 1
		off := 1
		sizes := make([]int, 0, count)
		sum := 0
		for i := 0; i < count-1; i++ {
			sz := 0
			for off < len(payload) {
				b := int(payload[off])
				off++
				sz += b
				if b != 255 {
					break
				}
			}
			sizes = append(sizes, sz)
			sum += sz
		}
		if off+sum > len(payload) {
			return
		}
		sizes = append(sizes, len(payload)-off-sum)
		for _, sz := range sizes {
			if sz > 0 && off+sz <= len(payload) {
				pkt := append([]byte(nil), payload[off:off+sz]...)
				*packets = append(*packets, pkt)
			}
			off += sz
		}
	case 2: // Fixed-size lacing
		count := int(payload[0]) + 1
		off := 1
		rem := len(payload) - off
		if count <= 0 || rem%count != 0 {
			return
		}
		sz := rem / count
		for i := 0; i < count; i++ {
			if sz > 0 && off+sz <= len(payload) {
				pkt := append([]byte(nil), payload[off:off+sz]...)
				*packets = append(*packets, pkt)
			}
			off += sz
		}
	case 3: // EBML lacing
		count := int(payload[0]) + 1
		off := 1
		sizes := make([]int, 0, count)
		sum := 0
		var prev int64
		for i := 0; i < count-1; i++ {
			v, vLen, _, err := readEBMLSize(payload, off)
			if err != nil {
				return
			}
			off += vLen
			var sz int64
			if i == 0 {
				sz = int64(v)
			} else {
				// Signed range offset for subsequent EBML lace sizes
				bias := (int64(1) << (7*uint(vLen) - 1)) - 1
				sz = prev + int64(v) - bias
			}
			if sz < 0 {
				return
			}
			prev = sz
			sizes = append(sizes, int(sz))
			sum += int(sz)
		}
		if off+sum > len(payload) {
			return
		}
		sizes = append(sizes, len(payload)-off-sum)
		for _, sz := range sizes {
			if sz > 0 && off+sz <= len(payload) {
				pkt := append([]byte(nil), payload[off:off+sz]...)
				*packets = append(*packets, pkt)
			}
			off += sz
		}
	}
}

func buildOpusHead(codecPrivate []byte, channels uint64) []byte {
	if len(codecPrivate) >= 19 && bytes.HasPrefix(codecPrivate, []byte("OpusHead")) {
		head := append([]byte(nil), codecPrivate...)
		head[8] = 1 // RFC 7845 version
		return head
	}
	if channels == 0 || channels > 255 {
		channels = 1
	}
	head := make([]byte, 19)
	copy(head[0:8], "OpusHead")
	head[8] = 1                               // version
	head[9] = byte(channels)                  // channel count
	binary.LittleEndian.PutUint16(head[10:12], 312)   // pre-skip (typical 6.5ms @ 48kHz)
	binary.LittleEndian.PutUint32(head[12:16], 48000) // input sample rate
	binary.LittleEndian.PutUint16(head[16:18], 0)     // output gain
	head[18] = 0                                      // channel mapping family 0
	return head
}

func buildOpusTags(vendor string) []byte {
	var buf bytes.Buffer
	buf.WriteString("OpusTags")
	_ = binary.Write(&buf, binary.LittleEndian, uint32(len(vendor)))
	buf.WriteString(vendor)
	_ = binary.Write(&buf, binary.LittleEndian, uint32(0)) // user comment list length
	return buf.Bytes()
}

// opusPacketSamples computes the number of 48kHz PCM samples in an Opus packet
// per RFC 6716 Section 3.1.
func opusPacketSamples(pkt []byte) int64 {
	if len(pkt) == 0 {
		return 960 // default 20ms @ 48kHz
	}
	toc := pkt[0]
	config := (toc >> 3) & 0x1F
	var frameSize int64
	switch {
	case config < 12: // SILK-only
		switch config % 4 {
		case 0:
			frameSize = 480 // 10ms
		case 1:
			frameSize = 960 // 20ms
		case 2:
			frameSize = 1920 // 40ms
		default:
			frameSize = 2880 // 60ms
		}
	case config < 16: // Hybrid
		if config%2 == 0 {
			frameSize = 480 // 10ms
		} else {
			frameSize = 960 // 20ms
		}
	default: // CELT-only
		switch config % 4 {
		case 0:
			frameSize = 120 // 2.5ms
		case 1:
			frameSize = 240 // 5ms
		case 2:
			frameSize = 480 // 10ms
		default:
			frameSize = 960 // 20ms
		}
	}

	var frameCount int64 = 1
	switch toc & 0x03 {
	case 0:
		frameCount = 1
	case 1, 2:
		frameCount = 2
	case 3:
		if len(pkt) >= 2 {
			frameCount = int64(pkt[1] & 0x3F)
			if frameCount == 0 {
				frameCount = 1
			}
		}
	}
	return frameSize * frameCount
}

func muxOggOpus(opusHead, opusTags []byte, packets [][]byte) []byte {
	var out bytes.Buffer
	serial := rand.Uint32()
	var seq uint32

	writeOggPage(&out, 0x02, 0, serial, seq, [][]byte{opusHead}) // BOS
	seq++
	writeOggPage(&out, 0x00, 0, serial, seq, [][]byte{opusTags})
	seq++

	var granule int64
	const packetsPerPage = 10
	for i := 0; i < len(packets); i += packetsPerPage {
		end := i + packetsPerPage
		if end > len(packets) {
			end = len(packets)
		}
		batch := packets[i:end]
		for _, p := range batch {
			granule += opusPacketSamples(p)
		}
		var headerType byte
		if end == len(packets) {
			headerType = 0x04 // EOS
		}
		writeOggPage(&out, headerType, uint64(granule), serial, seq, batch)
		seq++
	}
	return out.Bytes()
}

func writeOggPage(w *bytes.Buffer, headerType byte, granule uint64, serial, seq uint32, packets [][]byte) {
	var segs []byte
	var body bytes.Buffer
	for _, p := range packets {
		n := len(p)
		for n >= 255 {
			segs = append(segs, 255)
			n -= 255
		}
		segs = append(segs, byte(n))
		body.Write(p)
	}

	hdr := make([]byte, 27+len(segs))
	copy(hdr[0:4], "OggS")
	hdr[4] = 0 // stream structure version
	hdr[5] = headerType
	binary.LittleEndian.PutUint64(hdr[6:14], granule)
	binary.LittleEndian.PutUint32(hdr[14:18], serial)
	binary.LittleEndian.PutUint32(hdr[18:22], seq)
	// CRC at [22:26] left as 0 during calculation
	hdr[26] = byte(len(segs))
	copy(hdr[27:], segs)

	crc := oggCRC32(hdr, body.Bytes())
	binary.LittleEndian.PutUint32(hdr[22:26], crc)

	w.Write(hdr)
	w.Write(body.Bytes())
}

// OGG uses CRC-32 with polynomial 0x04C11DB7 (non-reflected, init 0, xorout 0).
var oggCRCTable = func() [256]uint32 {
	var tbl [256]uint32
	for i := 0; i < 256; i++ {
		r := uint32(i) << 24
		for j := 0; j < 8; j++ {
			if (r & 0x80000000) != 0 {
				r = (r << 1) ^ 0x04C11DB7
			} else {
				r <<= 1
			}
		}
		tbl[i] = r
	}
	return tbl
}()

func oggCRC32(hdr, body []byte) uint32 {
	var crc uint32
	for _, b := range hdr {
		crc = (crc << 8) ^ oggCRCTable[byte(crc>>24)^b]
	}
	for _, b := range body {
		crc = (crc << 8) ^ oggCRCTable[byte(crc>>24)^b]
	}
	return crc
}

func readEBMLID(data []byte, pos int) (uint64, int, error) {
	if pos >= len(data) {
		return 0, 0, errors.New("eof")
	}
	first := data[pos]
	var length int
	for i := 0; i < 4; i++ {
		if first&(0x80>>uint(i)) != 0 {
			length = i + 1
			break
		}
	}
	if length == 0 || pos+length > len(data) {
		return 0, 0, fmt.Errorf("invalid EBML id at %d", pos)
	}
	var id uint64
	for i := 0; i < length; i++ {
		id = (id << 8) | uint64(data[pos+i])
	}
	return id, length, nil
}

func readEBMLSize(data []byte, pos int) (uint64, int, bool, error) {
	if pos >= len(data) {
		return 0, 0, false, errors.New("eof")
	}
	first := data[pos]
	var length int
	var mask byte
	for i := 0; i < 8; i++ {
		bit := byte(0x80 >> uint(i))
		if first&bit != 0 {
			length = i + 1
			mask = bit - 1
			break
		}
	}
	if length == 0 || pos+length > len(data) {
		return 0, 0, false, fmt.Errorf("invalid EBML size at %d", pos)
	}
	val := uint64(first & mask)
	allOnes := (first & mask) == mask
	for i := 1; i < length; i++ {
		b := data[pos+i]
		val = (val << 8) | uint64(b)
		if b != 0xFF {
			allOnes = false
		}
	}
	return val, length, allOnes, nil
}

func readUint(b []byte) uint64 {
	var v uint64
	for _, c := range b {
		v = (v << 8) | uint64(c)
	}
	return v
}
