const LENGTH_FIELD_SIZE = 4; // 4byte: Uint32

const RESULT_HEADER_LEN_POSITION = 0;
const RESULT_HTML_LEN_POSITION = LENGTH_FIELD_SIZE * 1;
const RESULT_DATA_START = LENGTH_FIELD_SIZE * 2;

// The Wasm result starts with two little-endian byte lengths followed by UTF-8 text.
export const decodeSearchResult = (buffer: ArrayBuffer) => {
  const view = new DataView(buffer);
  const headerLength = view.getUint32(RESULT_HEADER_LEN_POSITION, true);
  const htmlLength = view.getUint32(RESULT_HTML_LEN_POSITION, true);
  const decoder = new TextDecoder();

  return {
    header: decoder.decode(new Uint8Array(buffer, RESULT_DATA_START, headerLength)),
    html: decoder.decode(new Uint8Array(buffer, RESULT_DATA_START + headerLength, htmlLength)),
  };
};
