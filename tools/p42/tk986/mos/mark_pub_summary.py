import json
r = json.load(open('/data/tk986/out/mark_pub.json'))
for c in r:
    n = c['case'].split('|')
    print(n[1], n[3], 'xc mark', c['xcorr_mark_vs_tape'], 'xc index', c['xcorr_index_vs_tape'], 'signed', c['mark_minus_index_signed_bps'], 'below', c['share_mark_below_index'])
    print('   idxk', c['index_kline']['high_minus_1hz_max_bps'], c['index_kline']['close_diff_bps_abs'], c['index_kline']['share_high_exceeds_0p5bps'], c['index_kline']['share_low_exceeds_0p5bps'])
    print('   range>=10 mark1hz', c['range_ratio']['tape_range_ge10']['mark_1hz'], '| index1hz', c['range_ratio']['tape_range_ge10']['index_1hz']['ratio'])
    print('   minutes', c['minutes'])
    if 'oi_public' in c:
        print('   oi_public', c['oi_public']['first_row_le95'])
