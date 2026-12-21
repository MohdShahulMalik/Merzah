use leptos::prelude::*;
use leptos::reactive::spawn_local;
use leptos_meta::Link;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;

use crate::components::icons::{
    BookIcon, ClapperboardIcon, ExternalLinkIcon, FileTextIcon, HeadphonesIcon, InboxIcon,
    PuzzleIcon,
};
use crate::models::education::LessonContentType;
use crate::components::skeleton::progress;
use crate::models::quiz::{QuestionType, QuizAnswer, QuizOnClient, QuizSubmission};
use crate::pages::layout::Enrollments;
use crate::server_functions::education::complete_lesson;
use crate::pages::prefetch::{lesson as load_lesson, lessons, take, warm};
use crate::server_functions::education_gamification::fetch_lesson_sidebar;
use crate::server_functions::education_quiz::fetch_quiz_for_lesson;
use crate::server_functions::education_quiz::submit_quiz;

const NOT_LOGGED_IN: &str = "You are not logged in";

fn content_type_icon(content_type: &LessonContentType) -> AnyView {
    match content_type {
        LessonContentType::Text => view! { <FileTextIcon class="h-4 w-4" /> }.into_any(),
        LessonContentType::Video => view! { <ClapperboardIcon class="h-4 w-4" /> }.into_any(),
        LessonContentType::Audio => view! { <HeadphonesIcon class="h-4 w-4" /> }.into_any(),
        LessonContentType::Pdf => view! { <BookIcon class="h-4 w-4" /> }.into_any(),
        LessonContentType::ExternalLink => {
            view! { <ExternalLinkIcon class="h-4 w-4" /> }.into_any()
        }
        LessonContentType::Mixed => view! { <PuzzleIcon class="h-4 w-4" /> }.into_any(),
    }
}

fn content_type_label(content_type: &LessonContentType) -> &'static str {
    match content_type {
        LessonContentType::Text => "Text",
        LessonContentType::Video => "Video",
        LessonContentType::Audio => "Audio",
        LessonContentType::Pdf => "PDF",
        LessonContentType::ExternalLink => "External link",
        LessonContentType::Mixed => "Mixed",
    }
}

// If `url` points at a YouTube video or playlist (watch?v= / playlist?list= /
// youtu.be/, or an already-embedded URL), return the matching youtube.com embed
// URL so the lesson can play without leaving the page. Direct media files return
// None and fall back to the <video> tag.
fn youtube_embed_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if !(trimmed.contains("youtube.com")
        || trimmed.contains("youtube-nocookie.com")
        || trimmed.contains("youtu.be"))
    {
        return None;
    }

    let query = trimmed.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut v_param: Option<&str> = None;
    let mut list_param: Option<&str> = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "v" if v_param.is_none() => v_param = Some(value),
            "list" if list_param.is_none() => list_param = Some(value),
            _ => {}
        }
    }

    if let Some(id) = v_param {
        return Some(format!(
            "https://www.youtube-nocookie.com/embed/{}?rel=0&playsinline=1",
            id
        ));
    }
    if let Some(list) = list_param {
        if trimmed.contains("/embed/videoseries") {
            return Some(
                trimmed
                    .replace("www.youtube.com", "www.youtube-nocookie.com")
                    .replace("youtube.com", "youtube-nocookie.com"),
            );
        }
        return Some(format!(
            "https://www.youtube-nocookie.com/embed/videoseries?list={}&rel=0&playsinline=1",
            list
        ));
    }
    // youtu.be/<id> or youtube.com/embed/<id> style links
    for segment in trimmed.split(['/', '?']) {
        if segment.len() == 11
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            if trimmed.contains("/embed/") {
                return Some(
                    trimmed
                        .replace("www.youtube.com", "www.youtube-nocookie.com")
                        .replace("youtube.com", "youtube-nocookie.com"),
                );
            }
            return Some(format!(
                "https://www.youtube-nocookie.com/embed/{}?rel=0&playsinline=1",
                segment
            ));
        }
    }
    None
}

/// Video id from a `youtube-nocookie.com/embed/<id>` URL, for the facade
/// thumbnail. Playlists (`embed/videoseries`) have no single video.
fn youtube_video_id(embed_url: &str) -> Option<String> {
    let rest = embed_url.split("/embed/").nth(1)?;
    let id = rest
        .split(['?', '&', '/'])
        .next()
        .unwrap_or_default()
        .trim();
    if id == "videoseries"
        || !(6..=20).contains(&id.len())
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    Some(id.to_string())
}

/// Lite YouTube embed: a thumbnail and play button cost one small image,
/// while the real iframe pulls in hundreds of KB of player JS. The iframe
/// (on the nocookie domain, autoplaying) is only created after the click
/// that asks for it, and the player domains are preconnected up front so
/// that click starts playing immediately.
#[component]
fn YoutubePlayer(embed_url: String, thumbnail_url: Option<String>, title: String) -> impl IntoView {
    let playing = RwSignal::new(false);
    let poster = thumbnail_url
        .filter(|url| !url.trim().is_empty())
        .or_else(|| {
            youtube_video_id(&embed_url)
                .map(|id| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"))
        });
    let play_url = {
        let separator = if embed_url.contains('?') { "&" } else { "?" };
        format!("{embed_url}{separator}autoplay=1")
    };
    let button_label = format!("Play video: {title}");
    let title_for_frame = title.clone();

    view! {
        <Link rel="preconnect" href="https://www.youtube-nocookie.com"/>
        <Link rel="preconnect" href="https://i.ytimg.com"/>
        <div class="relative aspect-video w-full overflow-hidden rounded-2xl border border-stroke-muted bg-black shadow-md">
            {move || {
                if playing.get() {
                    view! {
                        <iframe
                            src=play_url.clone()
                            title=title_for_frame.clone()
                            class="absolute inset-0 h-full w-full border-0"
                            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                            referrerpolicy="strict-origin-when-cross-origin"
                            allowfullscreen
                        ></iframe>
                    }
                    .into_any()
                } else {
                    view! {
                        <button
                            type="button"
                            class="group absolute inset-0 h-full w-full cursor-pointer focus-visible:outline-none"
                            aria-label=button_label.clone()
                            on:click=move |_| playing.set(true)
                        >
                            {poster
                                .as_ref()
                                .map(|url| {
                                    view! {
                                        <img
                                            src=url.clone()
                                            alt=""
                                            loading="eager"
                                            fetchpriority="high"
                                            decoding="async"
                                            width="640"
                                            height="360"
                                            class="h-full w-full object-cover"
                                        />
                                    }
                                })}
                            <span
                                class="absolute left-1/2 top-1/2 grid h-14 w-20 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-2xl border border-white/25 bg-black/75 shadow-lg transition-colors duration-200 group-hover:bg-black/90 group-focus-visible:outline-2 group-focus-visible:outline-offset-4 group-focus-visible:outline-white"
                                aria-hidden="true"
                            >
                                <svg width="28" height="28" viewBox="0 0 24 24" fill="white" class="ml-0.5">
                                    <path d="M8 5v14l11-7z" />
                                </svg>
                            </span>
                        </button>
                    }
                    .into_any()
                }
            }}
        </div>
    }
}

fn format_clock(total_seconds: i32) -> String {
    let seconds = total_seconds.max(0);

    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Fixed decorative waveform heights for the audio drill card.
const WAVE_BARS: [u8; 44] = [
    30, 60, 45, 85, 55, 95, 40, 70, 35, 80, 50, 65, 30, 75, 45, 60, 25, 55, 70, 40, 85, 50, 30,
    65, 90, 35, 55, 75, 45, 60, 25, 80, 40, 65, 85, 30, 55, 70, 45, 35, 60, 40, 50, 30,
];

#[component]
pub fn LessonPage() -> impl IntoView {
    let params = use_params_map();
    let lesson_id = move || params.with(|p| p.get("lesson_id").unwrap_or_default());

    let requests = lessons();
    let lesson = Resource::new(
        move || lesson_id(),
        move |lesson_id: String| async move {
            if lesson_id.is_empty() {
                return None;
            }

            if let Some(detail) = take(requests, &lesson_id).await {
                return Some(detail);
            }
            load_lesson(lesson_id).await
        },
    );

    let my_courses = expect_context::<Enrollments>();
    let sidebar = Resource::new(
        || (),
        |_| async move { fetch_lesson_sidebar().await.ok().and_then(|res| res.data) },
    );

    // Fetch the quiz in parallel with the lesson instead of after it: the
    // server answers None cheaply when the lesson has no quiz.
    let quiz = Resource::new(lesson_id, move |id| async move {
        if id.is_empty() {
            return None;
        }
        fetch_quiz_for_lesson(id)
            .await
            .ok()
            .and_then(|res| res.data)
    });

    Effect::new(move |_| {
        lesson.with(|value| {
            if let Some(Some(detail)) = value {
                for id in [&detail.prev_lesson_id, &detail.next_lesson_id].into_iter().flatten() {
                    warm(requests, id.clone(), load_lesson(id.clone()));
                }
            }
        });
    });

    let completing = RwSignal::new(false);
    let complete_error = RwSignal::new(None::<String>);
    let completed = RwSignal::new(None::<String>);
    let quiz_answers = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let quiz_submitting = RwSignal::new(false);
    let quiz_result = RwSignal::new(None::<Result<(i32, i32), String>>);

    let on_complete = move |_| {
        let id = lesson_id();

        if id.is_empty() || completing.get_untracked() {
            return;
        }

        completing.set(true);
        complete_error.set(None);

        spawn_local(async move {
            match complete_lesson(id.clone()).await {
                Ok(response) => {
                    if let Some(error) = response.error {
                        complete_error.set(Some(error));
                    } else {
                        my_courses.refetch();
                        if !completed.is_disposed() {
                            completed.set(Some(id));
                            sidebar.refetch();
                        }
                    }
                }
                Err(e) => complete_error.set(Some(e.to_string())),
            }

            completing.set(false);
        });
    };

    let error_banner = move || {
        complete_error.get().map(|message| {
            let needs_login = message == NOT_LOGGED_IN;

            view! {
                <div class="space-y-2 rounded-xl bg-rose-500/10 p-4 ring-1 ring-rose-500/20">
                    <p class="text-sm font-medium text-rose-700 break-words">{message}</p>

                    {needs_login
                        .then(|| {
                            view! {
                                <A
                                    href="/login"
                                    attr:class="inline-flex min-h-[44px] items-center gap-1 text-sm font-semibold text-sky-700 underline-offset-4 hover:underline"
                                >
                                    "Log in"
                                </A>
                            }
                        })}
                </div>
            }
        })
    };

    let on_quiz_submit = move |_| {
        if quiz_submitting.get_untracked() {
            return;
        }

        let answers_map = quiz_answers.get_untracked();
        let quiz_id = quiz
            .get_untracked()
            .flatten()
            .map(|quiz| quiz.id)
            .unwrap_or_default();

        if quiz_id.is_empty() {
            return;
        }

        quiz_submitting.set(true);
        quiz_result.set(None);

        let answers: Vec<QuizAnswer> = answers_map
            .into_iter()
            .map(|(question_id, answer)| QuizAnswer {
                question_id,
                answer,
            })
            .collect();

        spawn_local(async move {
            match submit_quiz(QuizSubmission { quiz_id, answers }).await {
                Ok(response) => {
                    if let Some(error) = response.error {
                        quiz_result.set(Some(Err(error)));
                    } else if let Some(result) = response.data {
                        quiz_result.set(Some(Ok((result.correct_count, result.total_questions))));
                    } else {
                        quiz_result.set(Some(Err("No result from the server".to_string())));
                    }
                }
                Err(e) => quiz_result.set(Some(Err(e.to_string()))),
            }

            quiz_submitting.set(false);
        });
    };

    view! {
        <div class="py-4 sm:py-6">
            <Suspense fallback=move || {
                view! {
                    <div class="mx-auto w-full max-w-[68rem] min-w-0 animate-pulse space-y-6">
                        <div class="h-10 w-56 rounded-xl bg-surface-700"></div>
                        <div class="h-72 w-full rounded-3xl border border-stroke-muted bg-surface-700 shadow-sm"></div>
                        <div class="h-40 w-full rounded-2xl border border-stroke-muted bg-surface-700"></div>
                        <span role="status" class="sr-only">"Loading lesson"</span>
                    </div>
                }
            }>
                {move || {
                    match lesson.get().flatten() {
                        None => {
                            view! {
                                <div class="mx-auto w-full max-w-[68rem] min-w-0 space-y-3 rounded-3xl border border-stroke-muted bg-surface-700 p-8 text-center shadow-sm">
                                    <InboxIcon class="mx-auto h-12 w-12 text-foreground-400" />
                                    <h1 class="text-xl font-bold text-foreground-900 sm:text-2xl">
                                        "Lesson not found."
                                    </h1>
                                    <p class="mx-auto max-w-sm text-sm text-foreground-600">
                                        "This lesson may have been removed or the link is out of date."
                                    </p>
                                    <A
                                        href="/learn"
                                        attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65]"
                                    >
                                        "Back to Learn"
                                    </A>
                                </div>
                            }
                            .into_any()
                        }
                        Some(detail) => {
                            let course_href = format!("/learn/courses/{}", detail.course_id);
                            let enrollment_id = detail.course_id.clone();
                            let completion_id = detail.id.clone();
                            let lesson_completed_on_server = detail.is_completed;
                            let is_complete = Memo::new(move |_| {
                                lesson_completed_on_server
                                    || completed.with(|id| id.as_ref() == Some(&completion_id))
                            });
                            let enrollment_href = course_href.clone();
                            let completion_next = detail.next_lesson_id.clone();
                            let video_url = detail.video_url.clone();
                            let audio_url = detail.audio_url.clone();
                            let thumbnail_url = detail.thumbnail_url.clone();
                            let show_audio = video_url.is_none() && audio_url.is_some();
                            let show_thumbnail = video_url.is_none()
                                && audio_url.is_none()
                                && thumbnail_url.is_some();
                            let video_clock = detail.video_duration_seconds.map(format_clock);
                            let prev_lesson_id = detail.prev_lesson_id.clone();
                            let next_lesson_id = detail.next_lesson_id.clone();
                            let content_type_label = content_type_label(&detail.content_type);
                            let content_type_icon = content_type_icon(&detail.content_type);
                            let course_title = detail.course_title.clone();
                            let module_title = detail.module_title.clone();

                            view! {
                                <article class="mx-auto w-full max-w-[68rem] min-w-0 space-y-6">
                                    <nav class="flex flex-wrap items-center gap-2 text-sm text-foreground-600" aria-label="Breadcrumb">
                                        <A href="/learn" attr:class="transition duration-300 ease-out hover:text-sky-600 dark:hover:text-sky-400">"Learning"</A>
                                        <span class="text-foreground-400" aria-hidden="true">"/"</span>
                                        <A href=course_href.clone() attr:class="transition duration-300 ease-out hover:text-sky-600 dark:hover:text-sky-400">
                                            {course_title.clone()}
                                        </A>
                                        <span class="text-foreground-400" aria-hidden="true">"/"</span>
                                        <span>{module_title.clone()}</span>
                                    </nav>

                                    <header class="relative overflow-hidden rounded-2xl border border-stroke-muted bg-surface-700 p-6 shadow-md">
                                        <div>
                                            <p class="text-[0.7rem] font-bold uppercase tracking-[0.18em] text-foreground-600">{module_title.clone()}</p>
                                            <h1 class="mt-1 break-words text-3xl font-bold leading-tight text-foreground-900 text-balance">
                                                {detail.title.clone()}
                                            </h1>
                                            <div class="mt-4 flex flex-wrap gap-2">
                                                <span class="inline-flex items-center gap-[0.35rem] rounded-lg bg-indigo-100 px-3 py-[0.3rem] text-xs font-semibold text-indigo-700">
                                                    <span aria-hidden="true">{content_type_icon}</span>
                                                    {content_type_label}
                                                </span>
                                                <span class="inline-flex items-center gap-[0.35rem] rounded-lg border border-stroke-muted bg-surface-800 px-3 py-[0.3rem] text-xs font-semibold text-foreground-600">{format!("{} min", detail.duration_minutes)}</span>
                                                {video_clock
                                                    .map(|clock| {
                                                        view! {
                                                            <span class="inline-flex items-center gap-[0.35rem] rounded-lg border border-stroke-muted bg-surface-800 px-3 py-[0.3rem] text-xs font-semibold text-foreground-600">{clock}</span>
                                                        }
                                                    })}
                                                {move || is_complete.get()
                                                    .then(|| {
                                                        view! { <span class="inline-flex items-center gap-[0.35rem] rounded-lg bg-emerald-100 px-3 py-[0.3rem] text-xs font-semibold text-emerald-700">"Completed"</span> }
                                                    })}
                                            </div>
                                        </div>
                                    </header>

                                    <div class="grid min-w-0 gap-6 lg:grid-cols-[minmax(0,1fr)_19rem]">
                                        <div class="min-w-0 space-y-6">
                                            {video_url
                                                .map(|url| {
                                                    let poster = thumbnail_url.clone();

                                                    if let Some(embed_url) = youtube_embed_url(&url) {
                                                        let title = detail.title.clone();

                                                        view! {
                                                            <YoutubePlayer
                                                                embed_url=embed_url
                                                                thumbnail_url=poster.clone()
                                                                title=title
                                                            />
                                                        }
                                                        .into_any()
                                                    } else {
                                                        view! {
                                                            <div class="relative aspect-[16/10] w-full overflow-hidden rounded-2xl border border-stroke-muted bg-indigo-400 shadow-md">
                                                                <video
                                                                    controls=true
                                                                    preload="metadata"
                                                                    src=url
                                                                    poster=poster.unwrap_or_default()
                                                                    class="h-full w-full object-cover"
                                                                ></video>
                                                            </div>
                                                        }
                                                        .into_any()
                                                    }
                                                })}

                                            {show_audio
                                                .then(|| audio_url.clone().unwrap_or_default())
                                                .map(|url| {
                                                    view! {
                                                        <section class="min-w-0 rounded-2xl border border-stroke-muted bg-surface-700 p-[1.1rem_1.15rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                            <p class="text-[0.7rem] font-bold uppercase tracking-[0.18em] text-foreground-600">"Audio lesson"</p>
                                                            <h3 class="mt-1 text-base font-bold text-foreground-900">"Listen, then recite along"</h3>
                                                            <div class="mt-3 flex items-center gap-3">
                                                                <span class="grid size-11 flex-none place-items-center rounded-xl bg-indigo-100 text-indigo-600 dark:bg-indigo-400/10 dark:text-indigo-400" aria-hidden="true">
                                                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                                                                        <path d="M8 5v14l11-7z" />
                                                                    </svg>
                                                                </span>
                                                                <span class="flex h-8 min-w-0 flex-1 items-end gap-[3px]" aria-hidden="true">
                                                                    {WAVE_BARS
                                                                        .into_iter()
                                                                        .map(|height| {
                                                                            view! {
                                                                                <i class="min-w-[2px] flex-1 rounded-[2px] bg-indigo-200" style=format!("height: {height}%")></i>
                                                                            }
                                                                        })
                                                                        .collect_view()}
                                                                </span>
                                                            </div>
                                                            <audio controls=true src=url class="mt-3 w-full"></audio>
                                                        </section>
                                                    }
                                                })}

                                            {show_thumbnail
                                                .then(|| thumbnail_url.clone().unwrap_or_default())
                                                .map(|url| {
                                                    view! {
                                                        <div class="relative aspect-[16/10] w-full overflow-hidden rounded-2xl border border-stroke-muted bg-indigo-400 shadow-md">
                                                                <img src=url alt=detail.title.clone() loading="eager" fetchpriority="high" decoding="async" width="640" height="400" class="block h-full w-full object-cover" />
                                                            </div>
                                                    }
                                                })}

                                            {(!detail.content.is_empty())
                                                .then(|| {
                                                    view! {
                                                        <section class="min-w-0 rounded-2xl border border-stroke-muted bg-surface-700 p-[1.1rem_1.15rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                            <h2 class="text-base font-bold text-foreground-900">"Lesson notes"</h2>
                                                            <hr class="my-3 border-stroke-muted" />
                                                            <p class="max-w-[68ch] whitespace-pre-line break-words text-base leading-relaxed text-foreground-600">
                                                                {detail.content.clone()}
                                                            </p>
                                                        </section>
                                                    }
                                                })}

                                            <div class="flex flex-wrap gap-3">
                                                {detail
                                                    .pdf_url
                                                    .clone()
                                                    .map(|url| {
                                                        view! {
                                                            <A
                                                                href=url
                                                                attr:target="_blank"
                                                                attr:rel="noopener noreferrer"
                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-stroke-muted bg-surface-700 text-foreground-600 no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-surface-800 hover:no-underline"
                                                            >
                                                                "Open PDF (opens in new tab)"
                                                            </A>
                                                        }
                                                    })}

                                                {detail
                                                    .external_url
                                                    .clone()
                                                    .map(|url| {
                                                        view! {
                                                            <A
                                                                href=url
                                                                attr:target="_blank"
                                                                attr:rel="noopener noreferrer"
                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-stroke-muted bg-surface-700 text-foreground-600 no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-surface-800 hover:no-underline"
                                                            >
                                                                "Open external resource"
                                                            </A>
                                                        }
                                                    })}
                                            </div>

                                            <section class="min-w-0 space-y-2">
                                                <h2 class="text-lg font-bold text-foreground-900">"Completion"</h2>

                                                <Suspense fallback=progress>
                                                {move || {
                                                let is_enrolled = my_courses.with(|rows| rows.as_ref().and_then(Option::as_deref).unwrap_or_default()
                                                    .iter().any(|row| row.course_id == enrollment_id));
                                                if is_enrolled {
                                                    if is_complete.get() {
                                                        view! {
                                                            <div class="relative overflow-hidden rounded-2xl border border-stroke-muted bg-surface-700 px-[1.25rem] py-[1.1rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                                <p class="text-[0.68rem] font-extrabold uppercase tracking-[0.16em] text-emerald-700">"Completed"</p>
                                                                <div class="mt-2 flex items-center gap-3">
                                                                    <span class="grid h-10 w-10 flex-none place-items-center rounded-full bg-emerald-100" aria-hidden="true">
                                                                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" class="text-emerald-700" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                                                                            <path d="M20 6 9 17l-5-5" />
                                                                        </svg>
                                                                    </span>
                                                                    <p class="text-sm font-semibold text-emerald-800">
                                                                        "Lesson completed — nice work."
                                                                    </p>
                                                                </div>
                                                                {completion_next
                                                                    .clone()
                                                                    .map(|next| {
                                                                        view! {
                                                                            <A
                                                                                href=format!("/learn/lessons/{next}")
                                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65] mt-3 inline-flex"
                                                                            >
                                                                                "Next lesson"
                                                                            </A>
                                                                        }
                                                                    })}
                                                            </div>
                                                        }
                                                        .into_any()
                                                    } else {
                                                        view! {
                                                            <div class="relative overflow-hidden rounded-2xl border border-stroke-muted bg-surface-700 px-[1.25rem] py-[1.1rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                                <p class="text-[0.68rem] font-extrabold uppercase tracking-[0.16em] text-indigo-600">"Enrolled · not finished"</p>
                                                                <p class="mt-1 text-sm text-foreground-600">
                                                                    "Marking this complete moves your course progress forward."
                                                                </p>
                                                                <button
                                                                    class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65] mt-3 w-full sm:w-auto"
                                                                    disabled=move || completing.get()
                                                                    on:click=on_complete
                                                                >
                                                                    <span aria-hidden="true">"✓"</span>
                                                                    "Mark as complete"
                                                                </button>
                                                                {move || {
                                                                    completing
                                                                        .get()
                                                                        .then(|| {
                                                                            view! { <p class="mt-2 text-sm font-medium text-foreground-600">"Saving…"</p> }
                                                                        })
                                                                }}
                                                                <div class="mt-3">{error_banner}</div>
                                                            </div>
                                                        }
                                                        .into_any()
                                                    }
                                                } else {
                                                    view! {
                                                        <div class="relative overflow-hidden rounded-2xl border border-stroke-muted bg-surface-700 px-[1.25rem] py-[1.1rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                            <p class="text-[0.68rem] font-extrabold uppercase tracking-[0.16em] text-foreground-600">"Not enrolled · preview"</p>
                                                            <p class="mt-1 text-sm text-foreground-600">
                                                                "You're previewing this lesson. Enroll to save progress, keep your streak and earn badges."
                                                            </p>
                                                            <A
                                                                href=enrollment_href.clone()
                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65] mt-3 w-full sm:w-auto"
                                                            >
                                                                "Go to course to enroll"
                                                            </A>
                                                        </div>
                                                    }
                                                    .into_any()
                                                }
                                                }}
                                                </Suspense>
                                            </section>

                                            <Suspense fallback=|| ()>
                                            {move || {
                                                quiz
                                                    .get()
                                                    .flatten()
                                                    .map(|quiz_data: QuizOnClient| {
                                                        let question_count = quiz_data.questions.len();

                                                        view! {
                                                            <section class="min-w-0 space-y-4 rounded-2xl border border-stroke-muted bg-surface-700 p-[1.1rem_1.15rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                                <div class="flex flex-wrap items-baseline gap-3">
                                                                    <h2 class="text-lg font-bold text-foreground-900">"Check your understanding"</h2>
                                                                    <span class="text-xs text-foreground-600">
                                                                        {format!("{question_count} generated questions · pass at {}%", (quiz_data.passing_score * 100.0) as i32)}
                                                                    </span>
                                                                </div>
                                                                <hr class="border-stroke-muted" />
                                                                {quiz_data
                                                                    .questions
                                                                    .into_iter()
                                                                    .enumerate()
                                                                    .map(|(index, question)| {
                                                                        let question_id = question.id.clone();
                                                                        let options = match question.question_type {
                                                                            QuestionType::TrueFalse => {
                                                                                vec!["True".to_string(), "False".to_string()]
                                                                            }
                                                                            QuestionType::MultipleChoice => {
                                                                                question.options.clone().unwrap_or_default()
                                                                            }
                                                                        };
                                                                        let name = format!("quiz-q-{question_id}");
                                                                        let question_id_for_radio = question_id.clone();

                                                                        view! {
                                                                            <div class="rounded-xl border border-stroke-muted bg-surface-800 p-[0.85rem_0.95rem]">
                                                                                <p class="font-bold leading-snug text-foreground-900 text-sm">
                                                                                    {format!("{} · {}", index + 1, question.question_text)}
                                                                                </p>
                                                                                <div class="mt-2 grid gap-2">
                                                                                    {options
                                                                                        .into_iter()
                                                                                        .map(|option| {
                                                                                            let answer_value = option.clone();
                                                                                            let question_id = question_id_for_radio.clone();
                                                                                            let name = name.clone();

                                                                                            view! {
                                                                                                <label class="flex cursor-pointer items-center gap-2 rounded-[0.6rem] border border-stroke-muted px-[0.65rem] py-[0.5rem] text-[0.88rem] text-foreground-600 hover:bg-surface-800 [&_input]:accent-indigo-500">
                                                                                                    <input
                                                                                                        type="radio"
                                                                                                        name=name
                                                                                                        value=answer_value.clone()
                                                                                                        on:change=move |_| {
                                                                                                            quiz_answers
                                                                                                                .update(|map| {
                                                                                                                    map.insert(question_id.clone(), answer_value.clone());
                                                                                                                });
                                                                                                        }
                                                                                                    />
                                                                                                    {option}
                                                                                                </label>
                                                                                            }
                                                                                        })
                                                                                        .collect_view()}
                                                                                </div>
                                                                            </div>
                                                                        }
                                                                    })
                                                                    .collect_view()}
                                                                <button
                                                                    class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65]"
                                                                    disabled=move || quiz_submitting.get()
                                                                    on:click=on_quiz_submit
                                                                >
                                                                    {move || {
                                                                        if quiz_submitting.get() {
                                                                            "Submitting…"
                                                                        } else {
                                                                            "Submit answers"
                                                                        }
                                                                    }}
                                                                </button>
                                                                {move || {
                                                                    quiz_result
                                                                        .get()
                                                                        .map(|result| {
                                                                            match result {
                                                                                Ok((correct, total)) => {
                                                                                    view! {
                                                                                        <p class="rounded-xl border border-emerald-300 bg-emerald-50 p-3 text-sm font-semibold text-emerald-800">
                                                                                            {format!("Result: {correct} of {total} correct — check the notes and try again any time.")}
                                                                                        </p>
                                                                                    }
                                                                                    .into_any()
                                                                                }
                                                                                Err(message) => {
                                                                                    view! {
                                                                                        <p class="rounded-xl border border-rose-300 bg-rose-50 p-3 text-sm font-medium text-rose-800">
                                                                                            {message}
                                                                                        </p>
                                                                                    }
                                                                                    .into_any()
                                                                                }
                                                                            }
                                                                        })
                                                                }}
                                                            </section>
                                                        }
                                                    })
                                            }}
                                            </Suspense>

                                            <nav class="grid gap-3 sm:grid-cols-2">
                                                {prev_lesson_id
                                                    .map(|prev| {
                                                        view! {
                                                            <A
                                                                href=format!("/learn/lessons/{prev}")
                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-stroke-muted bg-surface-700 text-foreground-600 no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-surface-800 hover:no-underline min-h-[3rem]"
                                                            >
                                                                "Previous lesson"
                                                            </A>
                                                        }
                                                    })}
                                                {next_lesson_id
                                                    .clone()
                                                    .map(|next| {
                                                        view! {
                                                            <A
                                                                href=format!("/learn/lessons/{next}")
                                                                attr:class="inline-flex items-center justify-center gap-2 min-h-11 px-[1.15rem] rounded-xl font-bold text-[0.9rem] border border-transparent bg-indigo-400 text-white no-underline transition-[background-color,border-color,color,transform,box-shadow] duration-200 hover:bg-indigo-500 hover:no-underline disabled:cursor-not-allowed disabled:opacity-[0.65] min-h-[3rem] sm:col-start-2"
                                                            >
                                                                "Next lesson"
                                                            </A>
                                                        }
                                                    })}
                                            </nav>
                                        </div>

                                        <aside class="min-w-0 space-y-4">
                                            <Suspense fallback=|| ()>
                                            {move || {
                                                sidebar
                                                    .get()
                                                    .flatten()
                                                    .map(|(streak_data, earned)| {
                                                        view! {
                                                            <section class="min-w-0 rounded-2xl border border-stroke-muted bg-surface-700 p-[1.1rem_1.15rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                                <p class="text-[0.7rem] font-bold uppercase tracking-[0.18em] text-foreground-600">"Your streak"</p>
                                                                <div class="mt-3 flex items-center gap-3">
                                                                    <span class="grid size-11 flex-none place-items-center rounded-xl bg-orange-100 text-orange-800" aria-hidden="true">
                                                                        <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor">
                                                                            <path d="M13 2s1 3-2 6-4 4.5-4 7a7 7 0 0 0 14 0c0-3-2-5-3-7-1.5 1.5-2 2-3 2 1-3 0-6-2-8z" />
                                                                        </svg>
                                                                    </span>
                                                                    <div class="min-w-0">
                                                                        <p class="text-lg font-bold leading-tight text-foreground-900">
                                                                            {format!("{}-day streak", streak_data.current_streak)}
                                                                        </p>
                                                                        <p class="text-xs text-foreground-600">
                                                                            {format!("Longest run: {} days", streak_data.longest_streak)}
                                                                        </p>
                                                                    </div>
                                                                </div>
                                                                {
                                                                    if earned.is_empty() {
                                                                        view! {
                                                                            <p class="mt-3 text-xs text-foreground-600">
                                                                                "Earn badges by completing lessons."
                                                                            </p>
                                                                        }
                                                                        .into_any()
                                                                    } else {
                                                                        view! {
                                                                            <div class="mt-3 flex gap-2">
                                                                                {earned
                                                                                    .into_iter()
                                                                                    .map(|achievement| {
                                                                                        view! {
                                                                                            <span class="min-w-0 flex-1 truncate rounded-lg bg-indigo-100 dark:bg-white/10 p-[0.5rem_0.35rem] text-center text-[0.66rem] font-bold text-indigo-700">{achievement}</span>
                                                                                        }
                                                                                    })
                                                                                    .collect_view()}
                                                                            </div>
                                                                        }
                                                                        .into_any()
                                                                    }}
                                                            </section>
                                                        }
                                                    })
                                            }}
                                            </Suspense>

                                            {
                                                let module_total = detail.module_lessons.len();
                                                let module_done = detail.module_lessons.iter()
                                                    .filter(|lesson| lesson.is_completed)
                                                    .count();
                                                let module_progress = if module_total > 0 {
                                                    (module_done as f32 / module_total as f32 * 100.0).round() as i32
                                                } else {
                                                    0
                                                };

                                                view! {
                                                    <section class="min-w-0 rounded-2xl border border-stroke-muted bg-surface-700 p-[1.1rem_1.15rem] shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                                                        <p class="text-[0.7rem] font-bold uppercase tracking-[0.18em] text-foreground-600">
                                                            {format!("Module · {module_title}")}
                                                        </p>
                                                        <ol class="mt-3 grid grid-cols-1 gap-1.5 text-sm">
                                                            {detail.module_lessons
                                                                .into_iter()
                                                                .enumerate()
                                                                .map(|(index, lesson)| {
                                                                    let lesson_id = lesson.id.clone();
                                                                    let href = format!("/learn/lessons/{lesson_id}");
                                                                    let lesson_is_done = lesson.is_completed;
                                                                    let lesson_is_current = !lesson_is_done && lesson.id == detail.id;

                                                                    view! {
                                                                        <li>
                                                                            <A
                                                                                href=href
                                                                                attr:class=if lesson_is_current {
                                                                                    "flex min-w-0 items-center gap-2 rounded-lg bg-indigo-100 dark:bg-white/10 px-2 py-1.5 no-underline"
                                                                                } else {
                                                                                    "flex min-w-0 items-center gap-2 rounded-lg px-2 py-1.5 no-underline"
                                                                                }
                                                                            >
                                                                                {if lesson_is_done {
                                                                                    view! {
                                                                                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" class="text-emerald-700" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                                            <path d="M20 6 9 17l-5-5" />
                                                                                        </svg>
                                                                                    }
                                                                                    .into_any()
                                                                                } else if lesson_is_current {
                                                                                    view! { <span class="inline-block size-2.5 flex-none rounded-full bg-indigo-500" aria-hidden="true"></span> }
                                                                                    .into_any()
                                                                                } else {
                                                                                    view! { <span class="inline-block size-[0.62rem] rounded-full border-2 border-stroke-muted" aria-hidden="true"></span> }
                                                                                    .into_any()
                                                                                }}
                                                                                <span class="min-w-0 flex-1 truncate text-foreground-600">
                                                                                    {format!("{}. {}", index + 1, lesson.title)}
                                                                                </span>
                                                                                <span class="ml-auto whitespace-nowrap text-xs text-foreground-600">
                                                                                    {format!("{} min", lesson.duration_minutes)}
                                                                                </span>
                                                                            </A>
                                                                        </li>
                                                                    }
                                                                })
                                                                .collect_view()}
                                                        </ol>
                                                        <div class="h-[0.4rem] overflow-hidden rounded-md bg-gray-200 mt-3">
                                                            <i class="block h-full bg-indigo-400" style=format!("width: {module_progress}%")></i>
                                                        </div>
                                                        <p class="mt-1 text-xs text-foreground-600">
                                                            {format!("Module progress · {module_done} of {module_total} done")}
                                                        </p>
                                                        <A
                                                            href=course_href.clone()
                                                            attr:class="mt-2 inline-flex text-xs font-semibold text-sky-600 transition duration-300 ease-out hover:text-sky-700 hover:underline dark:text-sky-400 dark:hover:text-sky-300"
                                                        >
                                                            "Back to course"
                                                        </A>
                                                    </section>
                                                }
                                            }
                                        </aside>
                                    </div>
                                </article>
                            }
                            .into_any()
                        }
                    }
                }}
            </Suspense>
        </div>
    }
}
