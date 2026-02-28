use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

pub struct ProgressReporter {
    multi: MultiProgress,
    verbose: bool,
}

impl ProgressReporter {
    pub fn new(verbose: bool) -> Self {
        Self {
            multi: MultiProgress::new(),
            verbose,
        }
    }

    pub fn create_spinner(&self, message: &str) -> Option<ProgressBar> {
        if !self.verbose {
            return None;
        }

        let pb = self.multi.add(ProgressBar::new_spinner());
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} {msg}")
                .unwrap(),
        );
        pb.set_message(message.to_string());
        pb.enable_steady_tick(std::time::Duration::from_millis(100));
        Some(pb)
    }

    pub fn create_progress_bar(&self, len: u64, message: &str) -> Option<ProgressBar> {
        if !self.verbose {
            return None;
        }

        let pb = self.multi.add(ProgressBar::new(len));
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg} ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );
        pb.set_message(message.to_string());
        Some(pb)
    }

    pub fn println(&self, msg: &str) {
        if self.verbose {
            let _ = self.multi.println(msg);
        }
    }
}
