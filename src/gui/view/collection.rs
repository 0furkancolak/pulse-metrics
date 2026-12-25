//! Measures in the background and hands every finished snapshot to the view.

use std::io;

use gpui::{AppContext, AsyncApp, Context, Task, WeakEntity};

use super::View;
use crate::collector::{Collector, ProcessScope};
use crate::gui::archive::Archive;
use crate::gui::history::Sample;
use crate::gui::state::COLLECTION_INTERVAL;
use crate::settings::{self, Settings, Switch};
use crate::{notification, paths};

/// Everything that is prepared before the first measurement.
struct Preparation {
    collector: Collector,
    settings: Settings,
    archive: Option<Archive>,
    earlier_samples: Vec<Sample>,
    /// What does not work, but does not keep the window from measuring either.
    problems: Vec<String>,
}

fn prepare() -> io::Result<Preparation> {
    let collector = Collector::new(ProcessScope::All)?;
    let mut problems = Vec::new();
    let mut settings = settings::load().unwrap_or_else(|error| {
        problems.push(error.to_string());
        Settings::default()
    });
    if settings.notifications == Switch::On
        && let Err(error) = notification::check_available()
    {
        problems.push(error.to_string());
        settings.notifications = Switch::Off;
    }
    let (archive, earlier_samples) = match open_archive(&settings) {
        Ok(Some((archive, samples))) => (Some(archive), samples),
        Ok(None) => (None, Vec::new()),
        Err(error) => {
            problems.push(format!("The history cannot be kept: {error}"));
            (None, Vec::new())
        }
    };
    Ok(Preparation { collector, settings, archive, earlier_samples, problems })
}

fn open_archive(settings: &Settings) -> io::Result<Option<(Archive, Vec<Sample>)>> {
    if settings.keep_history == Switch::Off {
        return Ok(None);
    }
    let folder = paths::state_directory().ok_or_else(|| io::Error::other("there is no home folder"))?;
    let now = std::time::UNIX_EPOCH.elapsed().map_or(0.0, |elapsed| elapsed.as_secs_f64());
    Archive::open(folder.join("history.tsv"), now).map(Some)
}

pub fn start_collecting(cx: &mut Context<View>) -> Task<()> {
    cx.spawn(async move |view, cx| {
        let prepared = cx.background_spawn(async { prepare() }).await;
        // An error here only means that the window is gone.
        let _ = match prepared {
            Ok(preparation) => collect_repeatedly(preparation, view, cx).await,
            Err(error) => view.update(cx, |view, cx| {
                view.problem = Some(error.to_string());
                cx.notify();
            }),
        };
    })
}

async fn collect_repeatedly(
    preparation: Preparation,
    view: WeakEntity<View>,
    cx: &mut AsyncApp,
) -> gpui::Result<()> {
    let Preparation { mut collector, settings, mut archive, earlier_samples, problems } = preparation;
    view.update(cx, |view, cx| {
        view.dashboard.set_thresholds(settings.thresholds);
        view.dashboard.restore(earlier_samples);
        if !problems.is_empty() {
            view.notify_user(problems.join(". "), cx);
        }
    })?;
    loop {
        // CPU usage is a difference between two readings, so even the first one waits.
        cx.background_executor().timer(COLLECTION_INTERVAL).await;
        let (returned, snapshot) = cx
            .background_spawn(async move {
                let snapshot = collector.collect();
                (collector, snapshot)
            })
            .await;
        collector = returned;
        let (new_alerts, sample) = view.update(cx, |view, cx| {
            let new_alerts = view.dashboard.record(snapshot);
            cx.notify();
            (new_alerts, view.dashboard.history.newest().cloned())
        })?;
        if settings.notifications == Switch::On {
            new_alerts.iter().for_each(|alert| notification::show(alert.to_string()));
        }
        if let (Some(open_archive), Some(sample)) = (archive.take(), sample) {
            let written = cx.background_spawn(async move { append(open_archive, &sample) }).await;
            match written {
                Ok(still_open) => archive = Some(still_open),
                Err(error) => {
                    let notice = format!("The history is no longer kept: {error}");
                    view.update(cx, |view, cx| view.notify_user(notice, cx))?;
                }
            }
        }
    }
}

fn append(mut archive: Archive, sample: &Sample) -> io::Result<Archive> {
    archive.append(sample)?;
    Ok(archive)
}
