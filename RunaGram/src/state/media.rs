use super::*;
use rune::open_path;

impl State {
    pub fn open_document(&mut self, file_id: Option<i32>, path: Option<PathBuf>) {
        if let Some(p) = path
            && p.exists()
        {
            let _ = open_path(p);
            return;
        }
        if let Some(fid) = file_id
            && fid != 0
        {
            self.media.pending_open_files.insert(fid);
            if let Some(td) = &self.td {
                td.download_file(fid, 24);
            }
        }
    }
}
