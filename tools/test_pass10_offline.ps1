# Exact CPU-only allowlist. Never fall back to running the whole GPU crate.
param(
    [switch]$Release,
    [ValidateRange(1, 1000)][int]$StressRuns = 1
)
$ErrorActionPreference = 'Stop'
$stress = 'list::thin::upload_tests::deferred_views_survive_concurrent_recording_reset_and_close'
$queueStress = 'pieces::pending::tests::concurrent_drains_preserve_publication_order_and_bytes'
$tests = @(
    'draw::tests::state_clear_and_replay_flags_behave_consistently'
    'draw::tests::target_reuse_requires_the_same_live_color_and_depth_allocations'
    'host::cardwait::only_a_signalled_event_completes_a_wait'
    'host::in_flight_tests::consecutive_and_trailing_barriers_do_not_hide_work_or_panic'
    'host::in_flight_tests::consecutive_trailing_barriers_preserve_preceding_draw'
    'host::in_flight_tests::enhanced_barrier_bounds_draw_window_and_records_only_stopped_pixel'
    'host::in_flight_tests::long_consecutive_barrier_run_keeps_preceding_stopped_and_following_draws'
    'host::in_flight_tests::stop_on_enhanced_barrier_exposes_adjacent_draws_and_deduplicates_learned_pixels'
    'host::in_flight_tests::stopped_clear_reports_target_generation_without_blame_on_the_next_mesh'
    'host::lazy_touch_and_submit_tests::dirty_masks_keep_every_field_until_the_recording_is_cleared'
    'host::lazy_touch_and_submit_tests::meet_orders_cross_queue_rt_writes_without_serializing_non_rt_work'
    'host::recent_holds::tests::collisions_preserve_two_exact_holds_and_reset_forgets_both'
    'host::target_views_and_card_before_tests::later_fences_do_not_release_an_earlier_target_or_its_writes'
    'host::target_views_and_card_before_tests::rtv_and_dsv_desc_keys_ignore_union_tail_bytes_and_distinguish_fields'
    'host::target_views_and_card_before_tests::shadow_sets_disjoint_detects_overlap_on_src_or_dst'
    'host::target_views_and_card_before_tests::view_slot_cache_epoch_clear_preserves_recent_slot_pins'
    'host::target_views_and_card_before_tests::view_slot_cache_hits_and_reuses_slots'
    'host::target_views_and_card_before_tests::view_slot_cache_never_evicts_recently_hit_slot_within_same_draw_batch'
    'list::thin::upload_tests::deferred_recording_pins_com_objects_until_drop'
    'list::thin::upload_tests::deferred_target_and_clear_snapshots_keep_resources_through_handoff'
    'list::thin::upload_tests::deferred_views_ignore_wrong_tags_and_preserve_typed_null_slots'
    $stress
    'mips::read_pool_tests::compaction_publish_cancels_stale_group_without_exchange'
    'object::tests::release_boxed_cleans_up_private_data_and_stale_title_name'
    'pieces::pending::tests::drain_keeps_unpublished_reservations_and_cancellation_is_local'
    $queueStress
    'ride::lead_in_is_discarded_and_cancelling_stops_sampling'
    'ride::profile_matches_curve_boundaries_and_includes_the_partial_tail'
    'rt::build_batch_tests::instance_upload_reuses_only_the_same_snapshot_and_retries_failure'
    'rt::live_parts_tests::live_parts_keeps_entry_arrays_aligned_and_filters_optional_holds'
)

Push-Location (Join-Path $PSScriptRoot '..')
try {
    $options = @('test', '--offline', '--locked', '-p', 'larp-gpu', '--lib', '--no-run', '--message-format=json-render-diagnostics')
    if ($Release) {
        $options += @('--release', '--target-dir', 'target/pass10c/build')
    }
    $artifacts = @(cargo @options | ForEach-Object {
        $item = $_ | ConvertFrom-Json
        if ($item.reason -eq 'compiler-artifact' -and $item.target.name -eq 'larp_gpu' -and
            $item.profile.test -and $item.executable) { $item.executable }
    })
    if ($LASTEXITCODE -ne 0 -or $artifacts.Count -ne 1) { throw 'Expected one larp-gpu test harness' }
    $harness = $artifacts[0]
    for ($i = 1; $i -le $StressRuns; $i++) {
        $selected = @(if ($i -eq 1) { $tests } else { $stress, $queueStress })
        $output = & $harness --exact @selected
        $code = $LASTEXITCODE
        $output
        if ($code -ne 0 -or -not ($output -match "^test result: ok\. $($selected.Count) passed;")) {
            throw "Incomplete CPU validation on run $i"
        }
    }
} finally {
    Pop-Location
}
