use leptos::prelude::*;

use crate::components::footer::Footer;

#[component]
pub fn Landing() -> impl IntoView {
    view! {
        <div class="font-sans antialiased overflow-x-hidden bg-surface-800 text-foreground-900">
            // ============================ HERO ============================
            <header class="relative flex flex-col text-center">
                <div class="relative z-0 mx-auto flex w-full max-w-3xl flex-col items-center px-6 pt-14 pb-36 md:pt-20">
                    <div class="inline-flex flex-col items-center select-none" aria-label="Merzah home">
                        <img
                            src="/assets/logo.webp"
                            alt="Merzah emblem"
                            width="224"
                            height="224"
                            fetchpriority="high"
                            class="w-24 h-24 md:w-28 md:h-28 rounded-full object-cover shadow-lg shadow-purple-950/20 ring-1 ring-purple-950/10"
                        />
                        <img
                            src="/assets/logo-text.webp"
                            alt="Merzah"
                            width="600"
                            height="193"
                            fetchpriority="high"
                            class="mt-6 h-14 md:h-16 w-auto"
                        />
                    </div>
                    <h1 class="mt-5 text-xl md:text-2xl font-semibold leading-snug text-foreground-900 antialiased">
                        "Growing in deen and dunya, together."
                    </h1>
                    <p class="mt-5 text-base md:text-lg leading-relaxed max-w-2xl text-foreground-600">
                        <span class="md:block md:whitespace-nowrap">
                            "Merzah gathers your masjid, your neighbors, and your growth into one home for"
                        </span>
                        <span class="md:block md:whitespace-nowrap">
                            "everyday faith. Join your community, stay close, and keep moving forward"
                        </span>
                        <span class="md:block md:whitespace-nowrap">"in deen and dunya, together every day."</span>
                    </p>
                    <div class="mt-9 flex w-full flex-col items-stretch justify-center gap-4 sm:w-auto sm:flex-row sm:flex-wrap sm:items-center">
                        <a
                            href="/register"
                            class="inline-flex w-full items-center justify-center px-7 py-3.5 rounded-2xl bg-indigo-400 hover:bg-indigo-500 transition-colors duration-300 cursor-pointer text-white text-base font-bold shadow-lg shadow-indigo-500/25 sm:w-auto"
                        >
                            "Get started"
                        </a>
                        <a
                            href="#community"
                            class="inline-flex w-full items-center justify-center px-7 py-3.5 rounded-2xl bg-transparent border-indigo-400 border-2 hover:bg-indigo-200/30 transition-colors duration-300 cursor-pointer text-indigo-400 text-base font-bold sm:w-auto"
                        >
                            "Explore more"
                        </a>
                    </div>
                </div>
            </header>

            // ======================= HIGHLIGHT CARDS =======================
            <section aria-label="What Merzah brings together" class="relative z-10">
                <div class="max-w-6xl mx-auto px-5 sm:px-8 -mt-24">
                    <div class="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                        <div class="flex flex-col rounded-2xl bg-surface-700 p-6 ring-1 ring-sky-200/70 dark:ring-sky-900/40 shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                            <span class="w-11 h-11 inline-flex items-center justify-center rounded-xl bg-sky-50 dark:bg-sky-400/10 ring-1 ring-sky-200/70 dark:ring-sky-400/30">
                                <svg
                                    class="w-6 h-6 text-sky-700 dark:text-sky-400"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                >
                                    <circle cx="12" cy="12" r="8.5" />
                                    <path stroke-linecap="round" d="M12 7.5V12l3 2" />
                                </svg>
                            </span>
                            <h2 class="mt-5 text-lg font-bold tracking-tight leading-tight text-foreground-900">
                                "Live Mosque Updates"
                            </h2>
                            <p class="mt-2 text-[15px] leading-relaxed text-foreground-600">
                                "Live Adhan and Iqamah updates from your masjid."
                            </p>
                            <div class="mt-auto">
                                <div class="relative mt-6 grid gap-2 border-t border-sky-200/70 pt-4 dark:border-sky-900/40">
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-[#d4a500] text-[11px] leading-none font-bold text-[#d4a500]"
                                        >
                                            "1"
                                        </span>
                                        <span>"Imam posts a time"</span>
                                    </p>
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-[#d4a500] text-[11px] leading-none font-bold text-[#23104a]"
                                        >
                                            "2"
                                        </span>
                                        <span>"You see it instantly"</span>
                                    </p>
                                </div>
                            </div>
                        </div>
                        <div class="flex flex-col rounded-2xl bg-surface-700 p-6 ring-1 ring-sky-200/70 dark:ring-sky-900/40 shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)]">
                            <span class="w-11 h-11 inline-flex items-center justify-center rounded-xl bg-sky-50 dark:bg-sky-400/10 ring-1 ring-sky-200/70 dark:ring-sky-400/30">
                                <svg
                                    class="w-6 h-6 text-sky-700 dark:text-sky-400"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                >
                                    <rect x="4" y="5.5" width="16" height="14" rx="2" />
                                    <path stroke-linecap="round" d="M4 10h16M8.5 3.5v4M15.5 3.5v4" />
                                </svg>
                            </span>
                            <h2 class="mt-5 text-lg font-bold tracking-tight leading-tight text-foreground-900">
                                "Community Events"
                            </h2>
                            <p class="mt-2 text-[15px] leading-relaxed text-foreground-600">
                                "Halaqahs, lectures, workshops, and local gatherings."
                            </p>
                            <div class="mt-auto">
                                <div class="relative mt-6 grid gap-2 border-t border-sky-200/70 pt-4 dark:border-sky-900/40">
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-[#d4a500] text-[11px] leading-none font-bold text-[#d4a500]"
                                        >
                                            "1"
                                        </span>
                                        <span>"A halaqah is posted near you"</span>
                                    </p>
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-[#d4a500] text-[11px] leading-none font-bold text-[#23104a]"
                                        >
                                            "2"
                                        </span>
                                        <span>"You just show up"</span>
                                    </p>
                                </div>
                            </div>
                        </div>
                        <div class="flex flex-col rounded-2xl bg-surface-700 p-6 ring-1 ring-sky-200/70 dark:ring-sky-900/40 shadow-[0_0.75rem_2rem_rgba(31,20,58,0.08)] sm:col-span-2 lg:col-span-1">
                            <span class="w-11 h-11 inline-flex items-center justify-center rounded-xl bg-sky-50 dark:bg-sky-400/10 ring-1 ring-sky-200/70 dark:ring-sky-400/30">
                                <svg
                                    class="w-6 h-6 text-sky-700 dark:text-sky-400"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    stroke-linejoin="round"
                                >
                                    <path
                                        stroke-linecap="round"
                                        d="M12 6.5C10.5 5.5 8.7 5 6.5 5c-1 0-1.9.1-2.5.3v13.2c.6-.2 1.5-.3 2.5-.3 2.2 0 4 .5 5.5 1.5 1.5-1 3.3-1.5 5.5-1.5 1 0 1.9.1 2.5.3V5.3c-.6-.2-1.5-.3-2.5-.3-2.2 0-4 .5-5.5 1.5zm0 0v13.2"
                                    />
                                </svg>
                            </span>
                            <h2 class="mt-5 text-lg font-bold tracking-tight leading-tight text-foreground-900">
                                "Learn for Deen and Dunya"
                            </h2>
                            <p class="mt-2 text-[15px] leading-relaxed text-foreground-600">
                                "Guided paths in Islamic knowledge, career, and life skills."
                            </p>
                            <div class="mt-auto">
                                <div class="relative mt-6 grid gap-2 border-t border-sky-200/70 pt-4 dark:border-sky-900/40">
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-[#d4a500] text-[11px] leading-none font-bold text-[#d4a500]"
                                        >
                                            "1"
                                        </span>
                                        <span>"Pick a path"</span>
                                    </p>
                                    <p class="flex items-center gap-2.5 text-sm text-foreground-600">
                                        <span
                                            aria-hidden="true"
                                            class="relative z-10 flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-[#d4a500] text-[11px] leading-none font-bold text-[#23104a]"
                                        >
                                            "2"
                                        </span>
                                        <span>"The next lesson is ready"</span>
                                    </p>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            // ===================== COMMUNITY STATEMENT =====================
            <section id="community" class="relative py-16 sm:py-24">
                <div class="max-w-6xl mx-auto px-5 sm:px-8 grid lg:grid-cols-2 gap-10 lg:gap-12 items-start">
                    <div>
                        <span class="inline-flex rounded-md bg-sky-50 dark:bg-sky-400/10 px-3 py-1.5 text-xs font-bold uppercase tracking-wide text-sky-700 dark:text-sky-400 ring-1 ring-sky-200/70 dark:ring-sky-400/30">
                            "How it works"
                        </span>
                        <h2 class="mt-4 text-3xl sm:text-4xl xl:text-5xl font-bold tracking-tight leading-tight text-foreground-900">
                            "Start in minutes."
                        </h2>
                        <p class="mt-6 text-base sm:text-lg leading-relaxed max-w-xl text-foreground-600">
                            "No setup, no noise. Just your masjid and community in one place."
                        </p>
                        <ul class="mt-8 space-y-4 text-[15px]">
                            <li class="flex gap-3">
                                <svg
                                    class="w-5 h-5 mt-0.5 shrink-0 text-[#d4a500]"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    stroke-linejoin="round"
                                >
                                    <rect x="7" y="7" width="10" height="10" rx="1" />
                                    <rect x="7" y="7" width="10" height="10" rx="1" transform="rotate(45 12 12)" />
                                    <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
                                </svg>
                                <span>
                                    <strong class="font-bold text-foreground-900">"Follow your masjid."</strong>
                                    <span class="text-foreground-600">
                                        " Get live Adhan and Iqamah updates straight from your imam."
                                    </span>
                                </span>
                            </li>
                            <li class="flex gap-3">
                                <svg
                                    class="w-5 h-5 mt-0.5 shrink-0 text-[#d4a500]"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    stroke-linejoin="round"
                                >
                                    <rect x="7" y="7" width="10" height="10" rx="1" />
                                    <rect x="7" y="7" width="10" height="10" rx="1" transform="rotate(45 12 12)" />
                                    <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
                                </svg>
                                <span>
                                    <strong class="font-bold text-foreground-900">"Join the week."</strong>
                                    <span class="text-foreground-600">
                                        " Find halaqahs, classes, and gatherings near you and show up."
                                    </span>
                                </span>
                            </li>
                            <li class="flex gap-3">
                                <svg
                                    class="w-5 h-5 mt-0.5 shrink-0 text-[#d4a500]"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.8"
                                    stroke-linejoin="round"
                                >
                                    <rect x="7" y="7" width="10" height="10" rx="1" />
                                    <rect x="7" y="7" width="10" height="10" rx="1" transform="rotate(45 12 12)" />
                                    <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
                                </svg>
                                <span>
                                    <strong class="font-bold text-foreground-900">"Keep growing."</strong>
                                    <span class="text-foreground-600">
                                        " Follow guided paths for Quran, family, work, and life skills."
                                    </span>
                                </span>
                            </li>
                        </ul>
                    </div>
                    <div class="rounded-2xl bg-surface-700 p-6 sm:p-8 ring-1 ring-sky-200/70 dark:ring-sky-900/40 shadow-lg">
                        <span class="inline-flex rounded-md bg-sky-50 dark:bg-sky-400/10 px-2 py-0.5 text-[0.65rem] font-semibold uppercase tracking-[0.14em] text-sky-700 dark:text-sky-400 ring-1 ring-sky-200/70 dark:ring-sky-400/30">
                            "From the founder"
                        </span>
                        <p class="font-serif mt-4 text-xl sm:text-2xl leading-snug font-bold text-foreground-900">
                            "“If we want a better future for Muslims, we must excel first in deen, then in dunya. I started Merzah to help us grow in both, together.”"
                        </p>
                    </div>
                </div>
            </section>

            // ============================ FOOTER ============================
            <Footer/>
        </div>
    }
}
